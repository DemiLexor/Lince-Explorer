//! Cambiar un comprimido por dentro: añadir archivos y carpetas, borrar, cambiar nombres y crear
//! carpetas, en ZIP, 7z y tar (también .tar.gz, .tar.xz y .tar.bz2).
//!
//! Ningún formato permite cambiar en su sitio, así que se escribe uno nuevo al lado copiando lo
//! que se queda y, si todo fue bien, sustituye al original (si algo falla, el original no se toca).
//! En ZIP lo que se queda se copia **sin descomprimir** (rápido aunque sea enorme); en 7z y tar se
//! vuelve a comprimir.

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use super::{Kind, kind_of};

/// Lo que se le hace al comprimido. Las rutas de dentro van con `/` y sin barra final.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// Borrar estos elementos (las carpetas, con todo lo de dentro).
    Delete(Vec<String>),
    /// Cambiar el nombre (o la ruta) de un elemento.
    Rename(String, String),
    /// Copiar estos archivos o carpetas del disco dentro de la carpeta `into` ("" = la raíz).
    Add { files: Vec<PathBuf>, into: String },
    /// Crear una carpeta vacía.
    NewFolder(String),
}

/// ¿Se puede cambiar por dentro este tipo de comprimido?
pub fn editable(archive: &Path) -> bool {
    matches!(kind_of(archive), Some(Kind::Zip | Kind::SevenZ | Kind::Tar | Kind::TarGz | Kind::TarXz | Kind::TarBz2))
}

/// ¿`name` es `p` o está dentro de `p`?
fn under(name: &str, p: &str) -> bool {
    let name = name.trim_end_matches('/');
    name.eq_ignore_ascii_case(p) || name.len() > p.len() && name.as_bytes()[p.len()] == b'/' && name[..p.len()].eq_ignore_ascii_case(p)
}

/// El nombre que tendrá `name` tras el cambio (None = se borra).
fn renamed(name: &str, edit: &Edit) -> Option<String> {
    match edit {
        Edit::Delete(list) => (!list.iter().any(|p| under(name, p))).then(|| name.to_string()),
        Edit::Rename(from, to) if under(name, from) => Some(format!("{to}{}", &name[from.len().min(name.len())..])),
        _ => Some(name.to_string()),
    }
}

/// Los archivos y carpetas a añadir, con su ruta dentro del comprimido.
fn additions(edit: &Edit) -> Vec<(PathBuf, String, bool)> {
    let mut out = Vec::new();
    match edit {
        Edit::Add { files, into } => {
            let base = if into.is_empty() { String::new() } else { format!("{into}/") };
            for f in files {
                let Some(name) = f.file_name() else { continue };
                walk(f, &format!("{base}{}", name.to_string_lossy()), &mut out);
            }
        }
        Edit::NewFolder(p) => out.push((PathBuf::new(), p.clone(), true)),
        _ => {}
    }
    out
}

fn walk(p: &Path, inner: &str, out: &mut Vec<(PathBuf, String, bool)>) {
    if p.is_dir() {
        out.push((p.to_path_buf(), inner.to_string(), true));
        let mut kids: Vec<PathBuf> = std::fs::read_dir(p).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default();
        kids.sort();
        for k in kids {
            let name = k.file_name().unwrap_or_default().to_string_lossy().into_owned();
            walk(&k, &format!("{inner}/{name}"), out);
        }
    } else if p.is_file() {
        out.push((p.to_path_buf(), inner.to_string(), false));
    }
}

/// Aplica `edit` a `archive`. Devuelve un error claro si el formato no se puede cambiar, si está
/// cifrado o si un nombre nuevo ya existe.
pub fn apply(archive: &Path, edit: &Edit, cancel: &AtomicBool) -> Result<(), String> {
    let kind = kind_of(archive).ok_or("No es un comprimido")?;
    if !editable(archive) {
        return Err("Este tipo de comprimido solo se puede leer (RAR e ISO)".into());
    }
    // Choques de nombres antes de escribir nada.
    let listing = super::open(archive)?;
    let exists = |p: &str| listing.get(p).is_some() || listing.is_dir(p);
    match edit {
        Edit::Rename(from, to) if !from.eq_ignore_ascii_case(to) && exists(to) => return Err(format!("Ya hay un elemento llamado «{}»", to.rsplit('/').next().unwrap_or(to))),
        Edit::NewFolder(p) if exists(p) => return Err("Ya existe una carpeta con ese nombre".into()),
        Edit::Add { .. } => {
            if let Some((_, inner, _)) = additions(edit).iter().find(|(_, inner, dir)| !dir && exists(inner)) {
                return Err(format!("Ya hay un «{}» dentro del comprimido", inner.rsplit('/').next().unwrap_or(inner)));
            }
        }
        _ => {}
    }
    let tmp = archive.with_file_name(format!(".{}.editando", archive.file_name().unwrap_or_default().to_string_lossy()));
    let r = match kind {
        Kind::Zip => zip(archive, &tmp, edit, cancel),
        Kind::SevenZ => seven(archive, &tmp, edit, cancel),
        _ => tar(kind, archive, &tmp, edit, cancel),
    };
    if let Err(e) = r {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, archive).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("No se pudo sustituir el comprimido: {e}")
    })
}

fn cancelled(c: &AtomicBool) -> Result<(), String> {
    if c.load(std::sync::atomic::Ordering::Relaxed) { Err("Cancelado".into()) } else { Ok(()) }
}

fn zip(archive: &Path, tmp: &Path, edit: &Edit, cancel: &AtomicBool) -> Result<(), String> {
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};
    let mut src = ZipArchive::new(BufReader::new(File::open(archive).map_err(|e| e.to_string())?)).map_err(|e| e.to_string())?;
    let mut w = ZipWriter::new(BufWriter::new(File::create(tmp).map_err(|e| e.to_string())?));
    for i in 0..src.len() {
        cancelled(cancel)?;
        let f = src.by_index_raw(i).map_err(|e| e.to_string())?;
        let name = f.name().map_err(|e| e.to_string())?.to_string();
        let dir = name.ends_with('/');
        let Some(new) = renamed(name.trim_end_matches('/'), edit) else { continue };
        let new = if dir { format!("{new}/") } else { new };
        if new == name { w.raw_copy_file(f) } else { w.raw_copy_file_rename(f, new) }.map_err(|e| e.to_string())?;
    }
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (path, inner, dir) in additions(edit) {
        cancelled(cancel)?;
        if dir {
            w.add_directory(format!("{inner}/"), opts).map_err(|e| e.to_string())?;
        } else {
            let big = path.metadata().map(|m| m.len() >= 0xFFFF_FFFF).unwrap_or(false);
            w.start_file(inner, opts.large_file(big)).map_err(|e| e.to_string())?;
            let mut r = BufReader::new(File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?);
            std::io::copy(&mut r, &mut w).map_err(|e| e.to_string())?;
        }
    }
    w.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn seven(archive: &Path, tmp: &Path, edit: &Edit, cancel: &AtomicBool) -> Result<(), String> {
    use sevenz_rust2::{ArchiveEntry, ArchiveReader, ArchiveWriter, Password};
    // Cifrado (una bóveda, un 7z con contraseña): se lee y se vuelve a escribir con la misma.
    let pw = super::password(archive);
    let mut w = ArchiveWriter::new(BufWriter::new(File::create(tmp).map_err(|e| e.to_string())?)).map_err(|e| e.to_string())?;
    if let Some(p) = &pw {
        w.set_content_methods(super::seven_methods(p, super::is_vault(archive)));
        w.set_encrypt_header(true);
    }
    let mut r = ArchiveReader::open(archive, pw.as_deref().map_or_else(Password::empty, Password::new)).map_err(|e| e.to_string())?;
    let mut err: Option<String> = None;
    r.for_each_entries(|e, data| {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            err = Some("Cancelado".into());
            return Ok(false);
        }
        if e.is_anti_item {
            return Ok(true);
        }
        let Some(new) = renamed(e.name().trim_end_matches('/'), edit) else {
            // Se salta: hay que leerlo igualmente para seguir en el bloque.
            std::io::copy(data, &mut std::io::sink())?;
            return Ok(true);
        };
        let mut ne: ArchiveEntry = e.clone();
        ne.name = new;
        let res = if e.is_directory() { w.push_archive_entry::<&[u8]>(ne, None).map(|_| ()) } else { w.push_archive_entry(ne, Some(data)).map(|_| ()) };
        if let Err(x) = res {
            err = Some(x.to_string());
            return Ok(false);
        }
        Ok(true)
    })
    .map_err(|e| e.to_string())?;
    if let Some(e) = err {
        return Err(e);
    }
    for (path, inner, dir) in additions(edit) {
        cancelled(cancel)?;
        if dir {
            w.push_archive_entry::<&[u8]>(ArchiveEntry::new_directory(&inner), None).map_err(|e| e.to_string())?;
        } else {
            let f = BufReader::new(File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?);
            w.push_archive_entry(ArchiveEntry::from_path(&path, inner), Some(f)).map_err(|e| e.to_string())?;
        }
    }
    w.finish().map_err(|e| e.to_string())?;
    Ok(())
}

fn tar(kind: Kind, archive: &Path, tmp: &Path, edit: &Edit, cancel: &AtomicBool) -> Result<(), String> {
    let out = BufWriter::with_capacity(256 * 1024, File::create(tmp).map_err(|e| e.to_string())?);
    let sink = match kind {
        Kind::TarGz => Sink::Gz(flate2::write::GzEncoder::new(out, flate2::Compression::default())),
        Kind::TarBz2 => Sink::Bz(bzip2::write::BzEncoder::new(out, bzip2::Compression::default())),
        Kind::TarXz => Sink::Xz(lzma_rust2::XzWriter::new(out, lzma_rust2::XzOptions::with_preset(6)).map_err(|e| e.to_string())?),
        _ => Sink::Plain(out),
    };
    let mut b = tar::Builder::new(sink);
    b.follow_symlinks(false);
    {
        let mut t = tar::Archive::new(super::tar_reader(kind, File::open(archive).map_err(|e| e.to_string())?));
        for e in t.entries().map_err(|e| e.to_string())? {
            cancelled(cancel)?;
            let mut e = e.map_err(|e| e.to_string())?;
            let name = e.path().map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
            let Some(new) = renamed(name.trim_end_matches('/'), edit) else { continue };
            let mut h = e.header().clone();
            let new = if h.entry_type().is_dir() { format!("{new}/") } else { new };
            b.append_data(&mut h, &new, &mut e).map_err(|e| e.to_string())?;
        }
    }
    for (path, inner, dir) in additions(edit) {
        cancelled(cancel)?;
        if dir {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(tar::EntryType::Directory);
            h.set_size(0);
            h.set_mode(0o755);
            h.set_mtime(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
            b.append_data(&mut h, format!("{inner}/"), std::io::empty()).map_err(|e| e.to_string())?;
        } else {
            b.append_path_with_name(&path, &inner).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    let sink = b.into_inner().map_err(|e| e.to_string())?;
    finish(kind, sink)
}

type Out = BufWriter<File>;

/// Dónde escribe el tar: tal cual o a través de su compresor.
enum Sink {
    Plain(Out),
    Gz(flate2::write::GzEncoder<Out>),
    Bz(bzip2::write::BzEncoder<Out>),
    Xz(lzma_rust2::XzWriter<Out>),
}

impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        match self {
            Sink::Plain(w) => w.write(b),
            Sink::Gz(w) => w.write(b),
            Sink::Bz(w) => w.write(b),
            Sink::Xz(w) => w.write(b),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Sink::Plain(w) => w.flush(),
            Sink::Gz(w) => w.flush(),
            Sink::Bz(w) => w.flush(),
            Sink::Xz(w) => w.flush(),
        }
    }
}

/// Cierra el compresor del tar (escribe lo que le quede y el final del formato).
fn finish(_kind: Kind, sink: Sink) -> Result<(), String> {
    let mut out = match sink {
        Sink::Plain(w) => w,
        Sink::Gz(w) => w.finish().map_err(|e| e.to_string())?,
        Sink::Bz(w) => w.finish().map_err(|e| e.to_string())?,
        Sink::Xz(w) => w.finish().map_err(|e| e.to_string())?,
    };
    out.flush().map_err(|e| e.to_string())
}

#[allow(dead_code)]
fn read_all(p: &Path) -> Vec<u8> {
    let mut v = Vec::new();
    let _ = File::open(p).and_then(|mut f| f.read_to_end(&mut v));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::{Pack, compress_with, extract_to};

    #[test]
    fn vault() {
        use crate::archive::{NEEDS_PASSWORD, create_vault, lock, open, set_password};
        let d = std::env::temp_dir().join(format!("exr-boveda-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("fotos")).unwrap();
        std::fs::write(d.join("fotos/playa.jpg"), vec![7u8; 50_000]).unwrap();
        std::fs::write(d.join("nota.txt"), "secreto").unwrap();
        let no = AtomicBool::new(false);
        // Vacía: se abre y se le mete algo.
        let v = d.join("Privado.lvault");
        create_vault(&v, "clave ñ 1", &[], &no).unwrap();
        assert_eq!(open(&v).unwrap().totals().0, 0);
        apply(&v, &Edit::Add { files: vec![d.join("nota.txt"), d.join("fotos")], into: String::new() }, &no).unwrap();
        apply(&v, &Edit::NewFolder("Vacía".into()), &no).unwrap();
        apply(&v, &Edit::Rename("nota.txt".into(), "Nota.txt".into()), &no).unwrap();
        let l = open(&v).unwrap();
        assert_eq!(l.totals().0, 2);
        assert!(l.get("Nota.txt").is_some() && l.get("fotos/playa.jpg").is_some_and(|n| n.size == 50_000) && l.is_dir("Vacía"));
        // Los nombres no se ven en el archivo.
        let raw = std::fs::read(&v).unwrap();
        assert!(!raw.windows(4).any(|w| w == b"Nota" || w == b"foto"));
        // Cerrada: pide la contraseña otra vez, y lo que se sacó al temporal desaparece.
        let out = crate::archive::materialize(&v.join("Nota.txt"), u64::MAX).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "secreto");
        assert!(lock(&v));
        assert!(!out.exists());
        assert_eq!(open(&v).err().unwrap(), NEEDS_PASSWORD);
        set_password(&v, "clave ñ 1");
        apply(&v, &Edit::Delete(vec!["fotos".into()]), &no).unwrap();
        assert_eq!(open(&v).unwrap().totals().0, 1);
        // Con contenido desde el principio.
        let w = d.join("Otra.lvault");
        create_vault(&w, "x", &[d.join("fotos")], &no).unwrap();
        assert!(open(&w).unwrap().get("fotos/playa.jpg").is_some());
        lock(&v);
        lock(&w);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Para las capturas: `LINCE_BOVEDA=ruta.lvault|contraseña|carpeta a meter`.
    #[test]
    #[ignore]
    fn boveda_de_ejemplo() {
        let spec = std::env::var("LINCE_BOVEDA").unwrap();
        let mut it = spec.split('|');
        let (dest, pw, src) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
        let kids: Vec<PathBuf> = std::fs::read_dir(src).unwrap().flatten().map(|e| e.path()).collect();
        crate::archive::create_vault(Path::new(dest), pw, &kids, &AtomicBool::new(false)).unwrap();
    }

    #[test]
    fn edit_zip_7z_tar() {
        let d = std::env::temp_dir().join(format!("exr-editar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src/carpeta/dentro")).unwrap();
        std::fs::write(d.join("src/carpeta/a.txt"), "a").unwrap();
        std::fs::write(d.join("src/carpeta/dentro/b.txt"), "b").unwrap();
        std::fs::write(d.join("src/suelto.txt"), "s").unwrap();
        std::fs::create_dir_all(d.join("nuevo/sub")).unwrap();
        std::fs::write(d.join("nuevo/sub/n.txt"), "n").unwrap();
        std::fs::write(d.join("extra.txt"), "e").unwrap();
        let no = AtomicBool::new(false);
        let srcs = vec![d.join("src/carpeta"), d.join("src/suelto.txt")];
        let mut archives = Vec::new();
        let z = d.join("x.zip");
        compress_with(&srcs, &z, &Pack::default(), &no).unwrap();
        archives.push(z);
        let s = d.join("x.7z");
        compress_with(&srcs, &s, &Pack { seven: true, password: None }, &no).unwrap();
        archives.push(s);
        // Los tar se hacen a partir del ZIP extraído, con la herramienta del sistema.
        for (name, flag) in [("x.tar", "-cf"), ("x.tar.gz", "-czf"), ("x.tar.bz2", "-cjf")] {
            let st = std::process::Command::new("tar").current_dir(d.join("src")).args([flag, d.join(name).to_str().unwrap(), "carpeta", "suelto.txt"]).status();
            if st.is_ok_and(|s| s.success()) {
                archives.push(d.join(name));
            }
        }
        assert!(archives.len() >= 3);
        for a in &archives {
            let label = a.file_name().unwrap().to_string_lossy().to_string();
            apply(a, &Edit::Delete(vec!["suelto.txt".into()]), &no).unwrap();
            apply(a, &Edit::Rename("carpeta".into(), "renombrada".into()), &no).unwrap();
            apply(a, &Edit::Add { files: vec![d.join("nuevo"), d.join("extra.txt")], into: "renombrada/dentro".into() }, &no).unwrap();
            apply(a, &Edit::NewFolder("vacía".into()), &no).unwrap();
            // Choque de nombres: no se toca nada.
            assert!(apply(a, &Edit::Rename("renombrada/a.txt".into(), "renombrada/dentro/b.txt".into()), &no).is_err(), "{label}");
            let out = d.join(format!("out-{label}"));
            extract_to(a, &out, &no).unwrap();
            assert!(!out.join("suelto.txt").exists(), "{label}");
            assert!(!out.join("carpeta").exists(), "{label}");
            assert_eq!(std::fs::read_to_string(out.join("renombrada/a.txt")).unwrap(), "a", "{label}");
            assert_eq!(std::fs::read_to_string(out.join("renombrada/dentro/b.txt")).unwrap(), "b", "{label}");
            assert_eq!(std::fs::read_to_string(out.join("renombrada/dentro/nuevo/sub/n.txt")).unwrap(), "n", "{label}");
            assert_eq!(std::fs::read_to_string(out.join("renombrada/dentro/extra.txt")).unwrap(), "e", "{label}");
            let l = crate::archive::open(a).unwrap();
            assert!(l.is_dir("vacía"), "{label}");
            assert!(!a.with_file_name(format!(".{label}.editando")).exists());
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
