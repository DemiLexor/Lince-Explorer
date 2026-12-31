//! Lector mínimo de imágenes ISO 9660 (con nombres largos Joliet si los hay). Suficiente para
//! ver y extraer CDs, DVDs e imágenes de instalación; las que solo traen UDF no se leen (Windows
//! las monta con doble clic).

use std::io::{Read, Seek, SeekFrom};

const SECTOR: u64 = 2048;

pub struct IsoNode {
    pub path: String,
    pub size: u64,
    pub modified: i64,
    pub dir: bool,
    lba: u32,
}

/// Todo lo que hay en la imagen, carpetas incluidas.
pub fn list<R: Read + Seek>(f: &mut R) -> Result<Vec<IsoNode>, String> {
    let (root_lba, root_len, joliet) = root(f)?;
    let mut out = Vec::new();
    let mut stack = vec![(String::new(), root_lba, root_len, 0usize)];
    let mut visited = std::collections::HashSet::new();
    while let Some((prefix, lba, len, depth)) = stack.pop() {
        if depth > 64 || !visited.insert(lba) || out.len() > 2_000_000 {
            continue;
        }
        for rec in read_dir(f, lba, len, joliet)? {
            let path = if prefix.is_empty() { rec.name.clone() } else { format!("{prefix}/{}", rec.name) };
            if rec.dir {
                stack.push((path.clone(), rec.lba, rec.len, depth + 1));
            }
            out.push(IsoNode { path, size: if rec.dir { 0 } else { rec.len as u64 }, modified: rec.modified, dir: rec.dir, lba: rec.lba });
        }
    }
    Ok(out)
}

pub fn reader<'a, R: Read + Seek>(f: &'a mut R, n: &IsoNode) -> std::io::Result<std::io::Take<&'a mut R>> {
    f.seek(SeekFrom::Start(n.lba as u64 * SECTOR))?;
    Ok(f.take(n.size))
}

/// El directorio raíz: el de Joliet si existe (nombres largos y con acentos), si no el primario.
fn root<R: Read + Seek>(f: &mut R) -> Result<(u32, u32, bool), String> {
    let mut primary = None;
    let mut joliet = None;
    let mut buf = [0u8; SECTOR as usize];
    for sector in 16..64u64 {
        f.seek(SeekFrom::Start(sector * SECTOR)).map_err(|e| e.to_string())?;
        if f.read_exact(&mut buf).is_err() {
            break;
        }
        if &buf[1..6] != b"CD001" {
            break;
        }
        let rec = &buf[156..190];
        let at = (u32le(&rec[2..]), u32le(&rec[10..]));
        match buf[0] {
            1 => primary = Some(at),
            2 if buf[88] == b'%' && buf[89] == b'/' && matches!(buf[90], b'@' | b'C' | b'E') => joliet = Some(at),
            255 => break,
            _ => {}
        }
    }
    match (joliet, primary) {
        (Some((l, n)), _) => Ok((l, n, true)),
        (None, Some((l, n))) => Ok((l, n, false)),
        _ => Err("No es una imagen ISO 9660 (las que solo traen UDF se abren con doble clic en Windows)".into()),
    }
}

struct Rec {
    name: String,
    lba: u32,
    len: u32,
    modified: i64,
    dir: bool,
}

fn read_dir<R: Read + Seek>(f: &mut R, lba: u32, len: u32, joliet: bool) -> Result<Vec<Rec>, String> {
    let len = len.min(64 << 20) as usize;
    let mut data = vec![0u8; len];
    f.seek(SeekFrom::Start(lba as u64 * SECTOR)).map_err(|e| e.to_string())?;
    f.read_exact(&mut data).map_err(|e| e.to_string())?;
    let mut out: Vec<Rec> = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let rl = data[i] as usize;
        if rl == 0 {
            // Los registros no cruzan sectores: lo que queda del sector es relleno.
            i = (i / SECTOR as usize + 1) * SECTOR as usize;
            continue;
        }
        if rl < 34 || i + rl > data.len() {
            break;
        }
        let r = &data[i..i + rl];
        let nl = r[32] as usize;
        if 33 + nl > rl {
            break;
        }
        let raw = &r[33..33 + nl];
        i += rl;
        if raw == [0] || raw == [1] {
            continue; // «.» y «..»
        }
        let flags = r[25];
        let name = if joliet {
            let u: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            String::from_utf16_lossy(&u)
        } else {
            String::from_utf8_lossy(raw).into_owned()
        };
        // «NOMBRE.TXT;1» → «NOMBRE.TXT»; «CARPETA.» → «CARPETA».
        let name = name.split(';').next().unwrap_or_default().trim_end_matches('.').to_string();
        if name.is_empty() {
            continue;
        }
        let rec = Rec { name, lba: u32le(&r[2..]), len: u32le(&r[10..]), modified: date(&r[18..25]), dir: flags & 2 != 0 };
        // Archivos de más de 4 GB partidos en varias extensiones seguidas: se suman.
        if let Some(prev) = out.last_mut()
            && !rec.dir
            && prev.name == rec.name
            && !prev.dir
        {
            prev.len = prev.len.saturating_add(rec.len);
            continue;
        }
        out.push(rec);
    }
    Ok(out)
}

fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn date(d: &[u8]) -> i64 {
    use chrono::TimeZone;
    let off = d[6] as i8 as i64 * 15 * 60_000;
    chrono::NaiveDate::from_ymd_opt(1900 + d[0] as i32, d[1] as u32, d[2] as u32)
        .and_then(|x| x.and_hms_opt(d[3] as u32, d[4] as u32, d[5] as u32))
        .map_or(0, |t| chrono::Utc.from_utc_datetime(&t).timestamp_millis() - off)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una ISO mínima hecha a mano: raíz con una carpeta «DOCS» y un archivo «HOLA.TXT;1».
    pub fn tiny_iso() -> Vec<u8> {
        let mut img = vec![0u8; 24 * SECTOR as usize];
        let rec = |name: &[u8], lba: u32, len: u32, dir: bool| -> Vec<u8> {
            let mut r = vec![0u8; 33 + name.len() + (name.len() + 1) % 2];
            r[0] = r.len() as u8;
            r[2..6].copy_from_slice(&lba.to_le_bytes());
            r[10..14].copy_from_slice(&len.to_le_bytes());
            r[18..25].copy_from_slice(&[124, 6, 15, 12, 30, 0, 0]);
            r[25] = if dir { 2 } else { 0 };
            r[32] = name.len() as u8;
            r[33..33 + name.len()].copy_from_slice(name);
            r
        };
        let put = |img: &mut Vec<u8>, sector: usize, recs: &[Vec<u8>]| {
            let mut at = sector * SECTOR as usize;
            for r in recs {
                img[at..at + r.len()].copy_from_slice(r);
                at += r.len();
            }
        };
        // Descriptor primario en el sector 16, terminador en el 17.
        let pvd = 16 * SECTOR as usize;
        img[pvd] = 1;
        img[pvd + 1..pvd + 6].copy_from_slice(b"CD001");
        let root = rec(&[0], 18, SECTOR as u32, true);
        img[pvd + 156..pvd + 156 + root.len()].copy_from_slice(&root);
        img[17 * SECTOR as usize] = 255;
        img[17 * SECTOR as usize + 1..17 * SECTOR as usize + 6].copy_from_slice(b"CD001");
        // Raíz (sector 18): ., .., DOCS (sector 19), HOLA.TXT (sector 20).
        put(&mut img, 18, &[rec(&[0], 18, 2048, true), rec(&[1], 18, 2048, true), rec(b"DOCS", 19, 2048, true), rec(b"HOLA.TXT;1", 20, 5, false)]);
        put(&mut img, 19, &[rec(&[0], 19, 2048, true), rec(&[1], 18, 2048, true), rec(b"DENTRO.MD;1", 21, 3, false)]);
        img[20 * SECTOR as usize..20 * SECTOR as usize + 5].copy_from_slice(b"hola!");
        img[21 * SECTOR as usize..21 * SECTOR as usize + 3].copy_from_slice(b"# x");
        img
    }

    #[test]
    fn reads_tiny_iso() {
        let mut c = std::io::Cursor::new(tiny_iso());
        let mut nodes = list(&mut c).unwrap();
        nodes.sort_by(|a, b| a.path.cmp(&b.path));
        let names: Vec<&str> = nodes.iter().map(|n| n.path.as_str()).collect();
        assert_eq!(names, ["DOCS", "DOCS/DENTRO.MD", "HOLA.TXT"]);
        let hola = nodes.iter().find(|n| n.path == "HOLA.TXT").unwrap();
        assert!(hola.modified > 0);
        let mut s = String::new();
        reader(&mut c, hola).unwrap().read_to_string(&mut s).unwrap();
        assert_eq!(s, "hola!");
    }
}
