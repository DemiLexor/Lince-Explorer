//! Vista previa de modelos 3D (.stl, .obj, .glb/.gltf, .fbx y .3mf): se dibujan por software, con sombreado y fondo
//! transparente, desde varios ángulos alrededor del modelo. Llegan como los fotogramas de un
//! vídeo: al pasar el ratón por encima se gira el modelo.

use std::path::Path;

use super::preview::Frame;

pub fn is_model(ext: &str) -> bool {
    matches!(ext, "stl" | "obj" | "glb" | "gltf" | "fbx" | "3mf")
}

type V3 = [f32; 3];

/// Como mucho tantos triángulos (los modelos enormes se dibujan con uno de cada N).
const MAX_TRIS: usize = 1_500_000;

pub fn load(path: &Path) -> Option<Vec<[V3; 3]>> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let mut tris = if ext == "3mf" {
        super::model3d_fmt::parse_3mf(path)?
    } else {
        let data = std::fs::read(super::wide::long_path(path)).ok()?;
        match ext.as_str() {
            "obj" => parse_obj(&data),
            "glb" | "gltf" => super::model3d_fmt::parse_gltf(&data, path)?,
            "fbx" => super::model3d_fmt::parse_fbx(&data)?,
            _ => parse_stl(&data)?,
        }
    };
    // Los modelos enormes se dibujan con uno de cada N triángulos.
    if tris.len() > MAX_TRIS {
        let step = tris.len().div_ceil(MAX_TRIS);
        tris = tris.into_iter().step_by(step).collect();
    }
    (!tris.is_empty()).then_some(tris)
}

pub fn parse_stl(d: &[u8]) -> Option<Vec<[V3; 3]>> {
    let binary_count = d.get(80..84).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let is_binary = binary_count.is_some_and(|n| 84 + n * 50 == d.len()) || !d.starts_with(b"solid");
    // El STL suele tener Z hacia arriba: se pasa a Y arriba.
    let up = |x: f32, y: f32, z: f32| [x, z, -y];
    if is_binary {
        let n = binary_count?.min((d.len().saturating_sub(84)) / 50);
        let f = |o: usize| f32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let mut out = Vec::with_capacity(n.min(MAX_TRIS));
        let step = n.div_ceil(MAX_TRIS).max(1);
        for k in (0..n).step_by(step) {
            let o = 84 + k * 50 + 12;
            out.push([0, 1, 2].map(|v| up(f(o + v * 12), f(o + v * 12 + 4), f(o + v * 12 + 8))));
        }
        return Some(out);
    }
    let text = String::from_utf8_lossy(d);
    let mut verts = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next() == Some("vertex") {
            let v: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 {
                verts.push(up(v[0], v[1], v[2]));
            }
        }
    }
    Some(verts.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
}

pub fn parse_obj(d: &[u8]) -> Vec<[V3; 3]> {
    let text = String::from_utf8_lossy(d);
    let mut verts: Vec<V3> = Vec::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let v: Vec<f32> = it.take(3).filter_map(|x| x.parse().ok()).collect();
                if v.len() == 3 {
                    verts.push([v[0], v[1], v[2]]);
                }
            }
            Some("f") => {
                let idx: Vec<usize> = it
                    .filter_map(|t| {
                        let i: i64 = t.split('/').next()?.parse().ok()?;
                        let i = if i < 0 { verts.len() as i64 + i } else { i - 1 };
                        (0..verts.len() as i64).contains(&i).then_some(i as usize)
                    })
                    .collect();
                for k in 1..idx.len().saturating_sub(1) {
                    out.push([verts[idx[0]], verts[idx[k]], verts[idx[k + 1]]]);
                }
                if out.len() >= MAX_TRIS {
                    break;
                }
            }
            _ => {}
        }
    }
    out
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Dibuja el modelo girado `yaw` radianes (y algo inclinado), `size` píxeles de lado.
pub fn render(tris: &[[V3; 3]], yaw: f32, size: usize) -> Frame {
    // Centrado y a escala.
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for t in tris {
        for v in t {
            for a in 0..3 {
                if v[a].is_finite() {
                    lo[a] = lo[a].min(v[a]);
                    hi[a] = hi[a].max(v[a]);
                }
            }
        }
    }
    let c = [0, 1, 2].map(|a| (lo[a] + hi[a]) / 2.0);
    let radius = (0..3).map(|a| (hi[a] - lo[a]) / 2.0).map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
    // Dibujado al doble y reducido: bordes suaves.
    let ss = 2;
    let n = size * ss;
    let scale = n as f32 * 0.46 / radius;
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = (-0.45f32).sin_cos();
    let xf = |v: V3| -> V3 {
        let (x, y, z) = (v[0] - c[0], v[1] - c[1], v[2] - c[2]);
        let (x, z) = (x * cy + z * sy, -x * sy + z * cy);
        let (y, z) = (y * cp - z * sp, y * sp + z * cp);
        [n as f32 / 2.0 + x * scale, n as f32 / 2.0 - y * scale, z * scale]
    };
    let light = {
        let l = [-0.4f32, 0.7, 0.6];
        let m = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        l.map(|x| x / m)
    };
    let mut depth = vec![f32::MIN; n * n];
    let mut shade = vec![0u8; n * n];
    let mut hit = vec![false; n * n];
    for t in tris {
        let [a, b, cc] = t.map(xf);
        let nrm = cross(sub(b, a), sub(cc, a));
        // Pantalla con Y hacia abajo: la normal sale invertida en Y.
        let nv = [nrm[0], -nrm[1], nrm[2]];
        let m = (nv[0] * nv[0] + nv[1] * nv[1] + nv[2] * nv[2]).sqrt();
        if !(m > 0.0) {
            continue;
        }
        let d = ((nv[0] * light[0] + nv[1] * light[1] + nv[2] * light[2]) / m).abs();
        let facing = (nv[2] / m).abs();
        let lum = (40.0 + 150.0 * d + 55.0 * facing).min(255.0) as u8;
        let minx = a[0].min(b[0]).min(cc[0]).floor().max(0.0) as i32;
        let maxx = a[0].max(b[0]).max(cc[0]).ceil().min(n as f32 - 1.0) as i32;
        let miny = a[1].min(b[1]).min(cc[1]).floor().max(0.0) as i32;
        let maxy = a[1].max(b[1]).max(cc[1]).ceil().min(n as f32 - 1.0) as i32;
        let area = (b[0] - a[0]) * (cc[1] - a[1]) - (b[1] - a[1]) * (cc[0] - a[0]);
        if area.abs() < 1e-12 || minx > maxx || miny > maxy {
            continue;
        }
        for py in miny..=maxy {
            for px in minx..=maxx {
                let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
                let w0 = ((b[0] - x) * (cc[1] - y) - (b[1] - y) * (cc[0] - x)) / area;
                let w1 = ((cc[0] - x) * (a[1] - y) - (cc[1] - y) * (a[0] - x)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * cc[2];
                let i = py as usize * n + px as usize;
                if z > depth[i] {
                    depth[i] = z;
                    shade[i] = lum;
                    hit[i] = true;
                }
            }
        }
    }
    // Reducir 2×2 → 1, con alfa (fondo transparente). Color: gris azulado, como el de macOS.
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let (mut l, mut cnt) = (0u32, 0u32);
            for dy in 0..ss {
                for dx in 0..ss {
                    let i = (y * ss + dy) * n + x * ss + dx;
                    if hit[i] {
                        l += shade[i] as u32;
                        cnt += 1;
                    }
                }
            }
            if cnt > 0 {
                let l = l as f32 / cnt as f32 / 255.0;
                let o = (y * size + x) * 4;
                rgba[o] = (l * 175.0 + 20.0) as u8;
                rgba[o + 1] = (l * 195.0 + 25.0) as u8;
                rgba[o + 2] = (l * 225.0 + 30.0).min(255.0) as u8;
                rgba[o + 3] = (cnt * 255 / (ss * ss) as u32) as u8;
            }
        }
    }
    Frame { size: [size, size], rgba }
}

/// Los `n` ángulos (el primero, de tres cuartos), cada uno según se termina.
pub fn frames(path: &Path, n: usize, size: usize, alive: &dyn Fn() -> bool, on_frame: &mut dyn FnMut(usize, usize, Frame)) -> bool {
    let Some(tris) = load(path) else { return false };
    for k in 0..n {
        if !alive() {
            break;
        }
        let yaw = 0.6 + k as f32 * std::f32::consts::TAU / n as f32;
        on_frame(k, n, render(&tris, yaw, size));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUBE_OBJ: &str = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 0 0 1\nv 1 0 1\nv 1 1 1\nv 0 1 1\n\
        f 1 2 3 4\nf 5 8 7 6\nf 1 5 6 2\nf 2 6 7 3\nf 3 7 8 4\nf 5 1 4 8\n";

    #[test]
    fn lee_obj_y_stl() {
        let t = parse_obj(CUBE_OBJ.as_bytes());
        assert_eq!(t.len(), 12);
        // El mismo cubo como STL de texto y binario.
        let mut ascii = String::from("solid c\n");
        let mut bin = vec![0u8; 80];
        bin.extend_from_slice(&(t.len() as u32).to_le_bytes());
        for tri in &t {
            ascii.push_str("facet normal 0 0 0\nouter loop\n");
            bin.extend_from_slice(&[0u8; 12]);
            for v in tri {
                ascii.push_str(&format!("vertex {} {} {}\n", v[0], v[1], v[2]));
                for x in v {
                    bin.extend_from_slice(&x.to_le_bytes());
                }
            }
            ascii.push_str("endloop\nendfacet\n");
            bin.extend_from_slice(&[0, 0]);
        }
        assert_eq!(parse_stl(ascii.as_bytes()).unwrap().len(), 12);
        assert_eq!(parse_stl(&bin).unwrap(), parse_stl(ascii.as_bytes()).unwrap());
    }

    #[test]
    fn dibuja_un_cubo() {
        let t = parse_obj(CUBE_OBJ.as_bytes());
        let f = render(&t, 0.6, 128);
        let opaque = f.rgba.chunks_exact(4).filter(|p| p[3] == 255).count();
        let clear = f.rgba.chunks_exact(4).filter(|p| p[3] == 0).count();
        // El cubo ocupa una parte buena del centro y deja fondo alrededor.
        assert!(opaque > 128 * 128 / 5 && clear > 128 * 128 / 5, "{opaque} {clear}");
        let center = (64 * 128 + 64) * 4;
        assert_eq!(f.rgba[center + 3], 255);
        // Varias caras: más de un tono.
        let tones: std::collections::HashSet<u8> = f.rgba.chunks_exact(4).filter(|p| p[3] == 255).map(|p| p[0]).collect();
        assert!(tones.len() >= 2);
    }
}
