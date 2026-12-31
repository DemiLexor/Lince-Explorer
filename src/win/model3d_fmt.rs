//! Lectores de modelos 3D para las miniaturas y la vista previa: glTF (.glb y .gltf), FBX
//! (binario y de texto) y 3MF (el de las impresoras 3D, con su miniatura si la trae). Solo la
//! geometría: triángulos en el espacio del mundo, con Y hacia arriba.

use std::io::Read;
use std::path::Path;

use serde_json::Value;

type V3 = [f32; 3];
type Tri = [V3; 3];
/// Matriz 4×4 por columnas (como la de glTF).
type M4 = [f32; 16];

const ID: M4 = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];

fn mul(a: &M4, b: &M4) -> M4 {
    let mut r = [0f32; 16];
    for c in 0..4 {
        for row in 0..4 {
            r[c * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[c * 4 + k]).sum();
        }
    }
    r
}

fn apply(m: &M4, v: V3) -> V3 {
    [0, 1, 2].map(|r| m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r])
}

fn trs(t: V3, q: [f32; 4], s: V3) -> M4 {
    let [x, y, z, w] = q;
    let r = [
        1. - 2. * (y * y + z * z),
        2. * (x * y + z * w),
        2. * (x * z - y * w),
        2. * (x * y - z * w),
        1. - 2. * (x * x + z * z),
        2. * (y * z + x * w),
        2. * (x * z + y * w),
        2. * (y * z - x * w),
        1. - 2. * (x * x + y * y),
    ];
    [
        r[0] * s[0], r[1] * s[0], r[2] * s[0], 0.,
        r[3] * s[1], r[4] * s[1], r[5] * s[1], 0.,
        r[6] * s[2], r[7] * s[2], r[8] * s[2], 0.,
        t[0], t[1], t[2], 1.,
    ]
}

fn tris_from(pos: &[V3], idx: &[u32], m: &M4, out: &mut Vec<Tri>) {
    let p = |i: u32| pos.get(i as usize).map(|v| apply(m, *v));
    for c in idx.chunks_exact(3) {
        if let (Some(a), Some(b), Some(cc)) = (p(c[0]), p(c[1]), p(c[2])) {
            out.push([a, b, cc]);
        }
    }
}

// --- glTF ---

fn b64(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for v in s.bytes().filter_map(val) {
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn parse_gltf(data: &[u8], path: &Path) -> Option<Vec<Tri>> {
    let u32_at = |o: usize| data.get(o..o + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let (json, bin): (Value, Option<&[u8]>) = if data.starts_with(b"glTF") {
        let jlen = u32_at(12)?;
        let json = serde_json::from_slice(data.get(20..20 + jlen)?).ok()?;
        let o = 20 + jlen;
        let bin = u32_at(o).and_then(|blen| data.get(o + 8..o + 8 + blen));
        (json, bin)
    } else {
        (serde_json::from_slice(data).ok()?, None)
    };
    let dir = path.parent().unwrap_or(Path::new("."));
    let buffers: Vec<Vec<u8>> = json["buffers"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|b| match b["uri"].as_str() {
                    None => bin.map(<[u8]>::to_vec).unwrap_or_default(),
                    Some(u) if u.starts_with("data:") => u.split_once(',').map(|(_, d)| b64(d)).unwrap_or_default(),
                    Some(u) => std::fs::read(dir.join(pct_decode(u))).unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let read = |acc: usize| -> Option<(Vec<f32>, usize)> {
        let a = &json["accessors"][acc];
        let view = &json["bufferViews"][a["bufferView"].as_u64()? as usize];
        let buf = buffers.get(view["buffer"].as_u64()? as usize)?;
        let comps = match a["type"].as_str()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            _ => return None,
        };
        let ct = a["componentType"].as_u64()?;
        let csize = match ct {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => return None,
        };
        let count = a["count"].as_u64()? as usize;
        let start = view["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let stride = view["byteStride"].as_u64().map(|s| s as usize).filter(|&s| s > 0).unwrap_or(comps * csize);
        let normalized = a["normalized"].as_bool().unwrap_or(false);
        let mut out = Vec::with_capacity(count * comps);
        for i in 0..count {
            for c in 0..comps {
                let o = start + i * stride + c * csize;
                let b = buf.get(o..o + csize)?;
                let v = match ct {
                    5126 => f32::from_le_bytes(b.try_into().ok()?),
                    5125 => u32::from_le_bytes(b.try_into().ok()?) as f32,
                    5123 => u16::from_le_bytes(b.try_into().ok()?) as f32 / if normalized { 65535.0 } else { 1.0 },
                    5122 => i16::from_le_bytes(b.try_into().ok()?) as f32 / if normalized { 32767.0 } else { 1.0 },
                    5121 => b[0] as f32 / if normalized { 255.0 } else { 1.0 },
                    _ => b[0] as i8 as f32 / if normalized { 127.0 } else { 1.0 },
                };
                out.push(v);
            }
        }
        Some((out, comps))
    };
    let mut out = Vec::new();
    let mesh_tris = |mesh: usize, m: &M4, out: &mut Vec<Tri>| {
        let Some(prims) = json["meshes"][mesh]["primitives"].as_array() else { return };
        for p in prims {
            if p["mode"].as_u64().unwrap_or(4) != 4 {
                continue;
            }
            let Some((pos, 3)) = p["attributes"]["POSITION"].as_u64().and_then(|a| read(a as usize)) else { continue };
            let pos: Vec<V3> = pos.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
            let idx: Vec<u32> = match p["indices"].as_u64().and_then(|a| read(a as usize)) {
                Some((v, 1)) => v.into_iter().map(|x| x as u32).collect(),
                _ => (0..pos.len() as u32).collect(),
            };
            tris_from(&pos, &idx, m, out);
        }
    };
    fn local(n: &Value) -> M4 {
        let f = |v: &Value, d: &[f32]| -> Vec<f32> { v.as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect()).filter(|x: &Vec<f32>| x.len() == d.len()).unwrap_or_else(|| d.to_vec()) };
        if n["matrix"].is_array() {
            let m = f(&n["matrix"], &ID);
            return m.try_into().unwrap_or(ID);
        }
        let t = f(&n["translation"], &[0., 0., 0.]);
        let r = f(&n["rotation"], &[0., 0., 0., 1.]);
        let s = f(&n["scale"], &[1., 1., 1.]);
        trs([t[0], t[1], t[2]], [r[0], r[1], r[2], r[3]], [s[0], s[1], s[2]])
    }
    let nodes = json["nodes"].as_array().cloned().unwrap_or_default();
    let roots: Vec<usize> = {
        let scene = json["scene"].as_u64().unwrap_or(0) as usize;
        match json["scenes"][scene]["nodes"].as_array() {
            Some(a) => a.iter().filter_map(|x| x.as_u64()).map(|x| x as usize).collect(),
            None => {
                // Sin escenas: los nodos que no son hijos de nadie.
                let kids: std::collections::HashSet<u64> = nodes.iter().flat_map(|n| n["children"].as_array().cloned().unwrap_or_default()).filter_map(|x| x.as_u64()).collect();
                (0..nodes.len()).filter(|i| !kids.contains(&(*i as u64))).collect()
            }
        }
    };
    let mut stack: Vec<(usize, M4, u32)> = roots.into_iter().map(|r| (r, ID, 0)).collect();
    while let Some((i, parent, depth)) = stack.pop() {
        let Some(n) = nodes.get(i) else { continue };
        if depth > 64 {
            continue;
        }
        let m = mul(&parent, &local(n));
        if let Some(mesh) = n["mesh"].as_u64() {
            mesh_tris(mesh as usize, &m, &mut out);
        }
        for c in n["children"].as_array().into_iter().flatten().filter_map(|x| x.as_u64()) {
            stack.push((c as usize, m, depth + 1));
        }
    }
    if out.is_empty() && nodes.is_empty() {
        for k in 0..json["meshes"].as_array().map_or(0, |a| a.len()) {
            mesh_tris(k, &ID, &mut out);
        }
    }
    Some(out)
}

// --- FBX ---

#[derive(Debug, Clone)]
enum Prop {
    Num(f64),
    Str(Vec<u8>),
    F64s(Vec<f64>),
    I64s(Vec<i64>),
}

struct Node {
    name: Vec<u8>,
    props: Vec<Prop>,
    kids: Vec<Node>,
}

fn fbx_nodes(d: &[u8], mut o: usize, end: usize, wide: bool, depth: u32, out: &mut Vec<Node>) -> Option<()> {
    let rd = |o: usize, n: usize| -> Option<u64> {
        let b = d.get(o..o + n)?;
        Some(if n == 8 { u64::from_le_bytes(b.try_into().ok()?) } else { u32::from_le_bytes(b.try_into().ok()?) as u64 })
    };
    let w = if wide { 8 } else { 4 };
    while o + 3 * w < end {
        let node_end = rd(o, w)? as usize;
        let nprops = rd(o + w, w)? as usize;
        let plen = rd(o + 2 * w, w)? as usize;
        let nlen = *d.get(o + 3 * w)? as usize;
        if node_end == 0 {
            break;
        }
        if node_end <= o || node_end > d.len() {
            return None;
        }
        let name = d.get(o + 3 * w + 1..o + 3 * w + 1 + nlen)?.to_vec();
        let mut p = o + 3 * w + 1 + nlen;
        let props_end = p + plen;
        // Solo hace falta leer lo de dentro de Objects y Connections.
        let wanted = depth > 0 || matches!(name.as_slice(), b"Objects" | b"Connections" | b"GlobalSettings");
        let mut props = Vec::new();
        if wanted {
            for _ in 0..nprops {
                let t = *d.get(p)?;
                p += 1;
                let prop = match t {
                    b'Y' => { p += 2; Prop::Num(i16::from_le_bytes(d.get(p - 2..p)?.try_into().ok()?) as f64) }
                    b'C' => { p += 1; Prop::Num(d[p - 1] as f64) }
                    b'I' => { p += 4; Prop::Num(i32::from_le_bytes(d.get(p - 4..p)?.try_into().ok()?) as f64) }
                    b'F' => { p += 4; Prop::Num(f32::from_le_bytes(d.get(p - 4..p)?.try_into().ok()?) as f64) }
                    b'D' => { p += 8; Prop::Num(f64::from_le_bytes(d.get(p - 8..p)?.try_into().ok()?)) }
                    b'L' => { p += 8; Prop::Num(i64::from_le_bytes(d.get(p - 8..p)?.try_into().ok()?) as f64) }
                    b'S' | b'R' => {
                        let n = rd(p, 4)? as usize;
                        p += 4 + n;
                        Prop::Str(d.get(p - n..p)?.to_vec())
                    }
                    b'f' | b'd' | b'l' | b'i' | b'b' => {
                        let (count, enc, clen) = (rd(p, 4)? as usize, rd(p + 4, 4)?, rd(p + 8, 4)? as usize);
                        p += 12;
                        let raw = d.get(p..p + clen)?;
                        p += clen;
                        let esize = match t { b'd' | b'l' => 8, b'b' => 1, _ => 4 };
                        let bytes: std::borrow::Cow<[u8]> = if enc == 1 {
                            let mut v = Vec::with_capacity(count * esize);
                            flate2::read::ZlibDecoder::new(raw).read_to_end(&mut v).ok()?;
                            v.into()
                        } else {
                            raw.into()
                        };
                        let it = bytes.chunks_exact(esize);
                        match t {
                            b'd' => Prop::F64s(it.map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()),
                            b'f' => Prop::F64s(it.map(|c| f32::from_le_bytes(c.try_into().unwrap()) as f64).collect()),
                            b'l' => Prop::I64s(it.map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect()),
                            b'i' => Prop::I64s(it.map(|c| i32::from_le_bytes(c.try_into().unwrap()) as i64).collect()),
                            _ => Prop::I64s(it.map(|c| c[0] as i64).collect()),
                        }
                    }
                    _ => return None,
                };
                props.push(prop);
            }
        }
        let mut kids = Vec::new();
        if wanted && props_end < node_end && depth < 32 {
            fbx_nodes(d, props_end, node_end, wide, depth + 1, &mut kids)?;
        }
        out.push(Node { name, props, kids });
        o = node_end;
    }
    Some(())
}

fn num(p: Option<&Prop>) -> Option<f64> {
    match p? {
        Prop::Num(n) => Some(*n),
        _ => None,
    }
}

/// Rotación de FBX (grados, orden XYZ: primero X, luego Y, luego Z).
fn euler(r: V3) -> M4 {
    let (sx, cx) = r[0].to_radians().sin_cos();
    let (sy, cy) = r[1].to_radians().sin_cos();
    let (sz, cz) = r[2].to_radians().sin_cos();
    let rx: M4 = [1., 0., 0., 0., 0., cx, sx, 0., 0., -sx, cx, 0., 0., 0., 0., 1.];
    let ry: M4 = [cy, 0., -sy, 0., 0., 1., 0., 0., sy, 0., cy, 0., 0., 0., 0., 1.];
    let rz: M4 = [cz, sz, 0., 0., -sz, cz, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
    mul(&rz, &mul(&ry, &rx))
}

fn polys(pos: &[V3], idx: &[i64], m: &M4, out: &mut Vec<Tri>) {
    let mut poly: Vec<u32> = Vec::new();
    let mut flat = Vec::new();
    for &i in idx {
        let (v, last) = if i < 0 { (!i, true) } else { (i, false) };
        poly.push(v as u32);
        if last {
            for k in 1..poly.len().saturating_sub(1) {
                flat.extend_from_slice(&[poly[0], poly[k], poly[k + 1]]);
            }
            poly.clear();
        }
    }
    tris_from(pos, &flat, m, out);
}

pub fn parse_fbx(d: &[u8]) -> Option<Vec<Tri>> {
    if !d.starts_with(b"Kaydara FBX Binary") {
        return parse_fbx_ascii(d);
    }
    let version = u32::from_le_bytes(d.get(23..27)?.try_into().ok()?);
    let mut top = Vec::new();
    fbx_nodes(d, 27, d.len(), version >= 7500, 0, &mut top)?;
    let objects = top.iter().find(|n| n.name == b"Objects")?;
    // Geometrías y modelos por id; conexiones hijo → padre.
    let mut geoms: Vec<(i64, Vec<V3>, Vec<i64>)> = Vec::new();
    let mut models: std::collections::HashMap<i64, M4> = Default::default();
    for n in &objects.kids {
        let id = num(n.props.first()).unwrap_or(0.0) as i64;
        if n.name == b"Geometry" {
            let mut pos = Vec::new();
            let mut idx = Vec::new();
            for k in &n.kids {
                match (k.name.as_slice(), k.props.first()) {
                    (b"Vertices", Some(Prop::F64s(v))) => pos = v.chunks_exact(3).map(|c| [c[0] as f32, c[1] as f32, c[2] as f32]).collect(),
                    (b"PolygonVertexIndex", Some(Prop::I64s(v))) => idx = v.clone(),
                    _ => {}
                }
            }
            if !pos.is_empty() {
                geoms.push((id, pos, idx));
            }
        } else if n.name == b"Model" {
            let (mut t, mut r, mut s) = ([0f32; 3], [0f32; 3], [1f32; 3]);
            if let Some(p70) = n.kids.iter().find(|k| k.name == b"Properties70") {
                for p in &p70.kids {
                    let Some(Prop::Str(name)) = p.props.first() else { continue };
                    let v = [4, 5, 6].map(|i| num(p.props.get(i)).unwrap_or(0.0) as f32);
                    match name.as_slice() {
                        b"Lcl Translation" => t = v,
                        b"Lcl Rotation" => r = v,
                        b"Lcl Scaling" => s = v,
                        _ => {}
                    }
                }
            }
            let mut m = euler(r);
            for c in 0..3 {
                for row in 0..3 {
                    m[c * 4 + row] *= s[c];
                }
            }
            m[12] = t[0];
            m[13] = t[1];
            m[14] = t[2];
            models.insert(id, m);
        }
    }
    let mut parent: std::collections::HashMap<i64, i64> = Default::default();
    if let Some(conns) = top.iter().find(|n| n.name == b"Connections") {
        for c in &conns.kids {
            if let (Some(Prop::Str(kind)), Some(a), Some(b)) = (c.props.first(), num(c.props.get(1)), num(c.props.get(2)))
                && kind == b"OO"
            {
                parent.entry(a as i64).or_insert(b as i64);
            }
        }
    }
    let world = |mut id: i64| -> M4 {
        let mut m = ID;
        for _ in 0..64 {
            match parent.get(&id) {
                Some(&p) if p != 0 => {
                    if let Some(pm) = models.get(&p) {
                        m = mul(pm, &m);
                    }
                    id = p;
                }
                _ => break,
            }
        }
        m
    };
    let mut out = Vec::new();
    for (id, pos, idx) in &geoms {
        let m = world(*id);
        if idx.is_empty() {
            let flat: Vec<u32> = (0..pos.len() as u32).collect();
            tris_from(pos, &flat, &m, &mut out);
        } else {
            polys(pos, idx, &m, &mut out);
        }
    }
    Some(out)
}

/// FBX de texto: solo los vértices y los polígonos de cada geometría (sin colocar las piezas).
fn parse_fbx_ascii(d: &[u8]) -> Option<Vec<Tri>> {
    let text = std::str::from_utf8(d).ok()?;
    if !text.contains("FBXHeaderExtension") {
        return None;
    }
    let numbers_after = |from: usize| -> (Vec<f64>, usize) {
        // Tras «Vertices: *N {» viene «a: 1,2,3…}»; en las versiones viejas, la lista directamente.
        let rest = &text[from..];
        let body_start = rest.find(['{', '\n']).map_or(0, |i| i + 1);
        let rest2 = &rest[body_start..];
        let rest2 = rest2.trim_start().strip_prefix("a:").unwrap_or(rest2);
        let end = rest2.find(|c: char| c.is_ascii_alphabetic() && c != 'e' && c != 'E' || c == '}').unwrap_or(rest2.len());
        let v = rest2[..end].split([',', ' ', '\n', '\r', '\t']).filter_map(|x| x.trim().parse::<f64>().ok()).collect();
        (v, from + body_start + end)
    };
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(i) = text[at..].find("Vertices:") {
        let (v, next) = numbers_after(at + i + 9);
        at = next;
        let pos: Vec<V3> = v.chunks_exact(3).map(|c| [c[0] as f32, c[1] as f32, c[2] as f32]).collect();
        let Some(j) = text[at..].find("PolygonVertexIndex:") else { break };
        let (ix, next) = numbers_after(at + j + 19);
        at = next;
        let idx: Vec<i64> = ix.into_iter().map(|x| x as i64).collect();
        polys(&pos, &idx, &ID, &mut out);
    }
    Some(out)
}

// --- 3MF ---

/// Los atributos de una etiqueta XML (`<vertex x="1" y="2" z="3"/>`).
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut s = tag;
    loop {
        let i = s.find(name)?;
        let before = s[..i].chars().last();
        let after = &s[i + name.len()..];
        if matches!(before, Some(' ' | '\t' | '\n' | '\r')) && let Some(rest) = after.trim_start().strip_prefix('=') {
            let rest = rest.trim_start();
            let q = rest.chars().next()?;
            let rest = &rest[1..];
            return rest.find(q).map(|e| &rest[..e]);
        }
        s = after;
    }
}

fn transform3mf(s: Option<&str>) -> M4 {
    let v: Vec<f32> = s.map(|s| s.split_whitespace().filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    if v.len() != 12 {
        return ID;
    }
    // 3MF: fila por fila (m00 m01 m02 m10 … m32), vector fila × matriz.
    [v[0], v[1], v[2], 0., v[3], v[4], v[5], 0., v[6], v[7], v[8], 0., v[9], v[10], v[11], 1.]
}

struct Obj3mf {
    pos: Vec<V3>,
    idx: Vec<u32>,
    comps: Vec<(Option<String>, String, M4)>,
}

fn parse_model_xml(xml: &str, objs: &mut std::collections::HashMap<(String, String), Obj3mf>, file: &str) -> Vec<(String, M4)> {
    let mut build = Vec::new();
    let mut cur: Option<(String, Obj3mf)> = None;
    let mut i = 0;
    while let Some(lt) = xml[i..].find('<') {
        let s = i + lt;
        let Some(gt) = xml[s..].find('>') else { break };
        let tag = &xml[s + 1..s + gt];
        i = s + gt + 1;
        let name_end = tag.find([' ', '/', '\t', '\n', '\r']).unwrap_or(tag.len());
        let name = tag[..name_end].rsplit(':').next().unwrap_or("");
        match name {
            "object" if !tag.starts_with('/') => {
                if let Some(id) = attr(tag, "id") {
                    cur = Some((id.to_string(), Obj3mf { pos: Vec::new(), idx: Vec::new(), comps: Vec::new() }));
                }
            }
            "vertex" => {
                if let Some((_, o)) = cur.as_mut() {
                    let f = |n| attr(tag, n).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
                    o.pos.push([f("x"), f("y"), f("z")]);
                }
            }
            "triangle" => {
                if let Some((_, o)) = cur.as_mut() {
                    let f = |n| attr(tag, n).and_then(|v| v.parse::<u32>().ok());
                    if let (Some(a), Some(bb), Some(c)) = (f("v1"), f("v2"), f("v3")) {
                        o.idx.extend_from_slice(&[a, bb, c]);
                    }
                }
            }
            "component" => {
                if let Some((_, o)) = cur.as_mut()
                    && let Some(id) = attr(tag, "objectid")
                {
                    o.comps.push((attr(tag, "p:path").or_else(|| attr(tag, "path")).map(|p| p.trim_start_matches('/').to_string()), id.to_string(), transform3mf(attr(tag, "transform"))));
                }
            }
            "item" => {
                if let Some(id) = attr(tag, "objectid") {
                    build.push((id.to_string(), transform3mf(attr(tag, "transform"))));
                }
            }
            _ if tag.starts_with('/') && tag[1..].rsplit(':').next() == Some("object") => {
                if let Some((id, o)) = cur.take() {
                    objs.insert((file.to_string(), id), o);
                }
            }
            _ => {}
        }
    }
    build
}

/// La miniatura que guardan muchos 3MF (Bambu Studio, PrusaSlicer, Cura…), en PNG.
pub fn thumbnail_3mf(path: &Path) -> Option<Vec<u8>> {
    let f = std::fs::File::open(super::wide::long_path(path)).ok()?;
    let mut z = zip::ZipArchive::new(std::io::BufReader::new(f)).ok()?;
    let names: Vec<String> = z.file_names().filter_map(|r| r.ok().map(|c| c.into_owned())).collect();
    let pick = ["Metadata/plate_1.png", "Metadata/thumbnail.png", "Thumbnails/thumbnail.png", "Metadata/thumbnail_middle.png"]
        .iter()
        .find_map(|w| names.iter().find(|n| n.eq_ignore_ascii_case(w)))
        .or_else(|| names.iter().find(|n| n.to_lowercase().ends_with(".png") && (n.to_lowercase().contains("thumbnail") || n.starts_with("Metadata/plate_"))))?
        .clone();
    let mut e = z.by_name(&pick).ok()?;
    if e.size() > 32 << 20 {
        return None;
    }
    let mut v = Vec::new();
    e.read_to_end(&mut v).ok()?;
    Some(v)
}

pub fn parse_3mf(path: &Path) -> Option<Vec<Tri>> {
    let f = std::fs::File::open(super::wide::long_path(path)).ok()?;
    let mut z = zip::ZipArchive::new(std::io::BufReader::new(f)).ok()?;
    let names: Vec<String> = z.file_names().filter_map(|r| r.ok().map(|c| c.into_owned())).filter(|n| n.to_lowercase().ends_with(".model")).collect();
    let mut objs = Default::default();
    let mut build = Vec::new();
    let mut main = String::new();
    for n in &names {
        let mut e = z.by_name(n).ok()?;
        if e.size() > 1 << 30 {
            continue;
        }
        let mut s = String::new();
        if e.read_to_string(&mut s).is_err() {
            continue;
        }
        let b = parse_model_xml(&s, &mut objs, n);
        if !b.is_empty() && build.is_empty() {
            build = b;
            main = n.clone();
        }
    }
    let mut out = Vec::new();
    fn emit(key: &(String, String), m: &M4, objs: &std::collections::HashMap<(String, String), Obj3mf>, out: &mut Vec<Tri>, depth: u32) {
        let Some(o) = objs.get(key) else { return };
        if depth > 16 {
            return;
        }
        tris_from(&o.pos, &o.idx, m, out);
        for (p, id, t) in &o.comps {
            let file = p.clone().unwrap_or_else(|| key.0.clone());
            emit(&(file, id.clone()), &mul(m, t), objs, out, depth + 1);
        }
    }
    if build.is_empty() {
        for (k, o) in &objs {
            if !o.idx.is_empty() {
                emit(k, &ID, &objs, &mut out, 0);
            }
        }
    } else {
        for (id, t) in &build {
            emit(&(main.clone(), id.clone()), t, &objs, &mut out, 0);
        }
    }
    // 3MF tiene Z hacia arriba: se pasa a Y arriba.
    for t in &mut out {
        for v in t.iter_mut() {
            *v = [v[0], v[2], -v[1]];
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gltf_con_datos_incrustados() {
        // Un triángulo, con el búfer en base64 y el nodo trasladado.
        let mut bin = Vec::new();
        for v in [0f32, 0., 0., 1., 0., 0., 0., 1., 0.] {
            bin.extend_from_slice(&v.to_le_bytes());
        }
        let enc = {
            const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
            let mut s = String::new();
            for c in bin.chunks(3) {
                let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
                for k in 0..4 {
                    if k <= c.len() {
                        s.push(A[(n >> (18 - 6 * k)) as usize & 63] as char);
                    }
                }
            }
            s
        };
        let json = format!(
            r#"{{"buffers":[{{"byteLength":36,"uri":"data:application/octet-stream;base64,{enc}"}}],"bufferViews":[{{"buffer":0,"byteLength":36}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],"nodes":[{{"mesh":0,"translation":[5,0,0]}}],"scenes":[{{"nodes":[0]}}]}}"#
        );
        let t = parse_gltf(json.as_bytes(), Path::new("x.gltf")).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0][1], [6.0, 0.0, 0.0]);
    }

    #[test]
    fn fbx_de_texto() {
        let s = "; FBX 7.4.0 project file\nFBXHeaderExtension:  {\n}\nObjects:  {\n Geometry: 1, \"Geometry::\", \"Mesh\" {\n  Vertices: *12 {\n   a: 0,0,0,1,0,0,1,1,0,0,1,0\n  }\n  PolygonVertexIndex: *4 {\n   a: 0,1,2,-4\n  }\n }\n}\n";
        let t = parse_fbx(s.as_bytes()).unwrap();
        assert_eq!(t.len(), 2);
    }

    #[test]
    fn modelo_3mf() {
        let xml = r#"<model><resources><object id="1" type="model"><mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices><triangles><triangle v1="0" v2="1" v3="2"/></triangles></mesh></object><object id="2"><components><component objectid="1" transform="1 0 0 0 1 0 0 0 1 10 0 0"/></components></object></resources><build><item objectid="2"/></build></model>"#;
        let mut objs = Default::default();
        let build = parse_model_xml(xml, &mut objs, "3D/3dmodel.model");
        assert_eq!(build.len(), 1);
        assert_eq!(objs.len(), 2);
    }
}

#[cfg(test)]
mod reales {
    /// Con LINCE_MODELOS=ruta1;ruta2…: lee y dibuja cada modelo y deja el RGBA en el temporal.
    #[test]
    #[ignore]
    fn modelos_reales() {
        let list = std::env::var("LINCE_MODELOS").expect("LINCE_MODELOS");
        let out = std::env::temp_dir().join("lince-modelos");
        let _ = std::fs::create_dir_all(&out);
        for (k, p) in list.split(';').enumerate() {
            let p = std::path::Path::new(p);
            let t0 = std::time::Instant::now();
            let tris = crate::win::model3d::load(p);
            let n = tris.as_ref().map_or(0, |t| t.len());
            eprintln!("{}: {} triángulos en {:?}", p.display(), n, t0.elapsed());
            if let Some(t) = tris {
                let f = crate::win::model3d::render(&t, 0.6, 128);
                std::fs::write(out.join(format!("{k}.rgba")), &f.rgba).unwrap();
            }
            if p.extension().is_some_and(|e| e == "3mf") {
                eprintln!("  miniatura 3mf: {:?} bytes", super::thumbnail_3mf(p).map(|v| v.len()));
            }
        }
    }
}
