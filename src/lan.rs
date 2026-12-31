//! Recibir archivos del teléfono por la red local (Wi-Fi): un servidor web pequeño que solo
//! existe mientras se tiene activado. El teléfono abre la dirección (o escanea el código QR),
//! elige archivos y se guardan en una carpeta del PC.
//!
//! Seguridad: la dirección lleva un código aleatorio (`/k3x9p2qa…`); sin él todo responde 404.
//! Los nombres se limpian (nada de rutas ni `..`) y nunca se pisa un archivo que ya exista.

use std::io::{Read, Write};
use std::net::{IpAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tiny_http::{Header, Method, Response, Server};

pub struct Received {
    pub name: String,
    pub path: Option<PathBuf>,
    pub size: u64,
    pub got: Arc<AtomicU64>,
    pub done: bool,
    pub error: Option<String>,
}

pub struct Receiver {
    pub url: String,
    pub dest: Arc<Mutex<PathBuf>>,
    /// Archivos del PC que el teléfono puede descargar.
    pub shared: Arc<Mutex<Vec<PathBuf>>>,
    /// Descargas hechas desde el teléfono.
    pub downloads: Arc<AtomicU64>,
    pub events: Arc<Mutex<Vec<Received>>>,
    server: Arc<Server>,
    stopped: Arc<AtomicBool>,
}

impl Drop for Receiver {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        self.server.unblock();
    }
}

/// La IP de este PC en la red local (la de la interfaz con salida; no envía nada).
pub fn local_ip() -> Option<IpAddr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.168.1.1:9").or_else(|_| s.connect("10.0.0.1:9")).ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

fn token() -> String {
    const ABC: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut b = [0u8; 10];
    getrandom::fill(&mut b).expect("aleatorio del sistema");
    b.iter().map(|x| ABC[*x as usize % ABC.len()] as char).collect()
}

/// Enciende el servidor. `changed` se llama cuando llega algo (para repintar).
pub fn start(dest: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Result<Receiver, String> {
    let ip = local_ip().ok_or("No hay conexión a una red local")?;
    let server = (8765..8780)
        .find_map(|port| Server::http(("0.0.0.0", port)).ok())
        .or_else(|| Server::http("0.0.0.0:0").ok())
        .ok_or("No se pudo abrir un puerto")?;
    let port = server.server_addr().to_ip().map(|a| a.port()).ok_or("Sin puerto")?;
    let tok = token();
    let url = format!("http://{ip}:{port}/{tok}");
    let server = Arc::new(server);
    let dest = Arc::new(Mutex::new(dest));
    let events: Arc<Mutex<Vec<Received>>> = Arc::default();
    let stopped = Arc::new(AtomicBool::new(false));
    let shared: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let downloads = Arc::new(AtomicU64::new(0));
    let changed: Arc<dyn Fn() + Send + Sync> = Arc::new(changed);
    {
        let (server, dest, events, stopped, shared, downloads) = (server.clone(), dest.clone(), events.clone(), stopped.clone(), shared.clone(), downloads.clone());
        std::thread::Builder::new()
            .name("lan".into())
            .spawn(move || {
                for req in server.incoming_requests() {
                    if stopped.load(Ordering::Relaxed) {
                        break;
                    }
                    let (tok, dest, events, changed, shared, downloads) = (tok.clone(), dest.clone(), events.clone(), changed.clone(), shared.clone(), downloads.clone());
                    // Cada petición en su hilo: una subida grande no bloquea a las demás.
                    let _ = std::thread::Builder::new().name("lan petición".into()).spawn(move || handle(req, &tok, &dest, &events, &shared, &downloads, &*changed));
                }
            })
            .map_err(|e| e.to_string())?;
    }
    Ok(Receiver { url, dest, shared, downloads, events, server, stopped })
}

fn handle(
    mut req: tiny_http::Request,
    tok: &str,
    dest: &Mutex<PathBuf>,
    events: &Mutex<Vec<Received>>,
    shared: &Mutex<Vec<PathBuf>>,
    downloads: &AtomicU64,
    changed: &(dyn Fn() + Send + Sync),
) {
    let url = req.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let path = path.trim_end_matches('/');
    let base = format!("/{tok}");
    let html = |s: String| Response::from_string(s).with_header(Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap());
    let json = |s: String, code: u16| Response::from_string(s).with_status_code(code).with_header(Header::from_bytes("Content-Type", "application/json").unwrap());
    match (req.method(), path) {
        (Method::Get, p) if p == base => {
            let pc = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "el PC".into());
            let _ = req.respond(html(PAGE.replace("{{PC}}", &escape_html(&pc))));
        }
        (Method::Post, p) if p == format!("{base}/subir") => {
            let name = query.split('&').find_map(|kv| kv.strip_prefix("nombre=")).map(percent_decode).unwrap_or_default();
            let size = req.body_length().unwrap_or(0) as u64;
            let Some(clean) = clean_name(&name) else {
                let _ = req.respond(json(r#"{"ok":false,"error":"nombre no válido"}"#.into(), 400));
                return;
            };
            let got = Arc::new(AtomicU64::new(0));
            let k = {
                let mut ev = events.lock().unwrap();
                ev.push(Received { name: clean.clone(), path: None, size, got: got.clone(), done: false, error: None });
                ev.len() - 1
            };
            changed();
            let dir = dest.lock().unwrap().clone();
            let r = save(req.as_reader(), &dir, &clean, size, &got, changed);
            let body = match &r {
                Ok(p) => format!(r#"{{"ok":true,"nombre":"{}"}}"#, json_escape(&p.file_name().unwrap_or_default().to_string_lossy())),
                Err(e) => format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(e)),
            };
            {
                let mut ev = events.lock().unwrap();
                let e = &mut ev[k];
                e.done = true;
                match r {
                    Ok(p) => e.path = Some(p),
                    Err(x) => e.error = Some(x),
                }
            }
            changed();
            let _ = req.respond(json(body, 200));
        }
        (Method::Get, p) if p == format!("{base}/lista") => {
            // Lo que el PC comparte: [{"i":0,"nombre":"…","tam":123}, …]
            let list = shared.lock().unwrap().clone();
            let items: Vec<String> = list
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let size = std::fs::metadata(p).ok()?.len();
                    Some(format!(r#"{{"i":{i},"nombre":"{}","tam":{size}}}"#, json_escape(&p.file_name()?.to_string_lossy())))
                })
                .collect();
            let _ = req.respond(json(format!("[{}]", items.join(",")), 200));
        }
        (Method::Get, p) if p.starts_with(&format!("{base}/bajar/")) => {
            let i: Option<usize> = p.rsplit('/').next().and_then(|x| x.parse().ok());
            let file = i.and_then(|i| shared.lock().unwrap().get(i).cloned());
            let Some(path) = file else {
                let _ = req.respond(Response::from_string("No encontrado").with_status_code(404));
                return;
            };
            match std::fs::File::open(&path) {
                Ok(f) => {
                    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
                    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    let ascii: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || ".-_ ".contains(c) { c } else { '_' }).collect();
                    let disp = format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{}", percent_encode(&name));
                    let headers = vec![
                        Header::from_bytes("Content-Type", "application/octet-stream").unwrap(),
                        Header::from_bytes("Content-Disposition", disp.as_bytes()).unwrap(),
                    ];
                    downloads.fetch_add(1, Ordering::Relaxed);
                    changed();
                    let _ = req.respond(Response::new(tiny_http::StatusCode(200), headers, std::io::BufReader::with_capacity(1 << 20, f), Some(len as usize), None));
                }
                Err(_) => {
                    let _ = req.respond(Response::from_string("No se puede leer").with_status_code(404));
                }
            }
        }
        _ => {
            let _ = req.respond(Response::from_string("No encontrado").with_status_code(404));
        }
    }
}

/// Guarda el cuerpo en `dir/name` (o «name (2)»…). Mientras llega se llama «.parcial».
fn save(r: &mut dyn Read, dir: &Path, name: &str, size: u64, got: &AtomicU64, changed: &(dyn Fn() + Send + Sync)) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = crate::archive::free_name(&dir.join(format!("{name}.parcial")));
    let res = (|| {
        let mut f = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(&tmp).map_err(|e| e.to_string())?);
        let mut buf = vec![0u8; 256 * 1024];
        let mut total = 0u64;
        let mut last = 0u64;
        loop {
            let n = r.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            total += n as u64;
            got.store(total, Ordering::Relaxed);
            if total - last > 4 << 20 {
                last = total;
                changed();
            }
        }
        f.flush().map_err(|e| e.to_string())?;
        if total < size {
            return Err("La transferencia se cortó".to_string());
        }
        Ok(())
    })();
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let out = crate::archive::free_name(&dir.join(name));
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Solo el nombre del archivo, sin carpetas ni caracteres que Windows no admite.
fn clean_name(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next()?;
    let s: String = base.chars().map(|c| if "<>:\"|?*".contains(c) || (c as u32) < 32 { '_' } else { c }).collect();
    let s = s.trim().trim_end_matches(['.', ' ']).to_string();
    if s.is_empty() || s == "." || s == ".." {
        return None;
    }
    // Nombres reservados de Windows (CON, NUL, COM1…).
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
    Some(if reserved { format!("_{s}") } else { s }.chars().take(200).collect())
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                        continue;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn json_escape(s: &str) -> String {
    s.chars().flat_map(|c| match c {
        '"' => "\\\"".chars().collect::<Vec<_>>(),
        '\\' => "\\\\".chars().collect(),
        c if (c as u32) < 32 => format!("\\u{:04x}", c as u32).chars().collect(),
        c => vec![c],
    }).collect()
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// El código QR de `text` como píxeles (true = negro), con su lado.
pub fn qr(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M).ok()?;
    let w = code.width();
    let px = code.to_colors().into_iter().map(|c| c == qrcode::Color::Dark).collect();
    Some((w, px))
}

const PAGE: &str = r#"<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Enviar a {{PC}}</title>
<style>
:root{color-scheme:light dark;--bg:#f5f5f7;--card:#fff;--text:#1d1d1f;--muted:#6e6e73;--accent:#007aff;--line:#e5e5ea}
@media (prefers-color-scheme:dark){:root{--bg:#1c1c1e;--card:#2c2c2e;--text:#f5f5f7;--muted:#98989d;--line:#3a3a3c}}
*{box-sizing:border-box}body{margin:0;font:16px -apple-system,system-ui,"Segoe UI",Roboto,sans-serif;background:var(--bg);color:var(--text)}
main{max-width:520px;margin:0 auto;padding:28px 18px}
h1{font-size:26px;margin:8px 0 4px}p{color:var(--muted);margin:0 0 22px}
.drop{display:block;background:var(--card);border:2px dashed var(--line);border-radius:18px;padding:34px 18px;text-align:center;cursor:pointer}
.drop.over{border-color:var(--accent)}
.btn{display:inline-block;background:var(--accent);color:#fff;border-radius:12px;padding:14px 26px;font-weight:600;font-size:17px}
.hint{display:block;margin-top:12px;color:var(--muted);font-size:14px}
input{display:none}ul{list-style:none;padding:0;margin:22px 0 0}
li{background:var(--card);border-radius:14px;padding:12px 14px;margin-bottom:10px}
.row{display:flex;justify-content:space-between;gap:10px}.name{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.st{color:var(--muted);font-size:14px;white-space:nowrap}.ok{color:#34c759}.err{color:#ff3b30}
.dl{display:block;text-decoration:none;color:var(--text)}.dl .st{color:var(--accent)}
h2{font-size:19px;margin:28px 0 10px}
.bar{height:6px;background:var(--line);border-radius:3px;margin-top:8px;overflow:hidden}.bar i{display:block;height:100%;width:0;background:var(--accent)}
</style></head><body><main>
<h1>Enviar a {{PC}}</h1>
<p>Los archivos van y vienen entre el móvil y el PC por tu red Wi‑Fi, sin pasar por internet.</p>
<label class="drop" id="drop"><span class="btn">Elegir archivos</span><span class="hint">Fotos, vídeos o cualquier archivo. Puedes elegir varios.</span>
<input type="file" id="f" multiple></label>
<ul id="list"></ul>
<section id="pc" hidden><h2>Desde el PC</h2><ul id="shared"></ul></section>
</main><script>
const list=document.getElementById('list'),f=document.getElementById('f'),drop=document.getElementById('drop');
let queue=[],busy=false;
function size(n){const u=['B','KB','MB','GB'];let i=0;while(n>=1024&&i<3){n/=1024;i++}return(i?n.toFixed(1):n)+' '+u[i]}
function add(files){for(const file of files){const li=document.createElement('li');
li.innerHTML='<div class="row"><span class="name"></span><span class="st">En cola</span></div><div class="bar"><i></i></div>';
li.querySelector('.name').textContent=file.name;list.prepend(li);queue.push({file,li})}next()}
function next(){if(busy||!queue.length)return;busy=true;const {file,li}=queue.shift();
const st=li.querySelector('.st'),bar=li.querySelector('.bar i');const x=new XMLHttpRequest();
x.open('POST',location.pathname.replace(/\/$/,'')+'/subir?nombre='+encodeURIComponent(file.name));
x.upload.onprogress=e=>{if(e.lengthComputable){bar.style.width=(e.loaded*100/e.total)+'%';st.textContent=size(e.loaded)+' de '+size(e.total)}};
x.onload=()=>{let r={};try{r=JSON.parse(x.responseText)}catch(e){}
if(r.ok){bar.style.width='100%';st.textContent='Enviado ✓';st.className='st ok'}else{st.textContent=r.error||'Error';st.className='st err'}busy=false;next()};
x.onerror=()=>{st.textContent='Sin conexión con el PC';st.className='st err';busy=false;next()};
st.textContent='Enviando…';x.send(file)}
f.onchange=()=>{add(f.files);f.value=''};
drop.ondragover=e=>{e.preventDefault();drop.classList.add('over')};drop.ondragleave=()=>drop.classList.remove('over');
drop.ondrop=e=>{e.preventDefault();drop.classList.remove('over');add(e.dataTransfer.files)};
const base=location.pathname.replace(/\/$/,'');let last='';
function poll(){fetch(base+'/lista').then(r=>r.json()).then(l=>{const k=JSON.stringify(l);if(k===last)return;last=k;
const ul=document.getElementById('shared');ul.innerHTML='';document.getElementById('pc').hidden=!l.length;
for(const it of l){const li=document.createElement('li');const a=document.createElement('a');a.className='dl';a.href=base+'/bajar/'+it.i;a.download=it.nombre;
a.innerHTML='<div class="row"><span class="name"></span><span class="st">Descargar · '+size(it.tam)+'</span></div>';a.querySelector('.name').textContent=it.nombre;li.appendChild(a);ul.appendChild(li)}}).catch(()=>{})}
poll();setInterval(poll,3000);
</script></body></html>"#;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpStream;

    fn http(addr: &str, req: &[u8]) -> (u16, String) {
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(req).unwrap();
        let mut r = BufReader::new(s);
        let mut status = String::new();
        r.read_line(&mut status).unwrap();
        let code = status.split(' ').nth(1).unwrap().parse().unwrap();
        let mut rest = String::new();
        let _ = r.read_to_string(&mut rest);
        (code, rest)
    }

    #[test]
    fn names_and_decoding() {
        assert_eq!(clean_name("../../win.ini").as_deref(), Some("win.ini"));
        assert_eq!(clean_name("C:\\x\\foto.jpg").as_deref(), Some("foto.jpg"));
        assert_eq!(clean_name("a:b?.txt").as_deref(), Some("a_b_.txt"));
        assert_eq!(clean_name("con.txt").as_deref(), Some("_con.txt"));
        assert_eq!(clean_name(".."), None);
        assert_eq!(percent_decode("Foto%20a%C3%B1o.jpg"), "Foto año.jpg");
        assert_eq!(percent_decode("100%"), "100%");
        let (w, px) = qr("http://192.168.1.5:8765/abc").unwrap();
        assert_eq!(px.len(), w * w);
    }

    #[test]
    fn upload_end_to_end() {
        let Some(_) = local_ip() else { return }; // sin red en la máquina de pruebas
        let d = std::env::temp_dir().join(format!("exr-lan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let rx = start(d.clone(), || {}).unwrap();
        let after = rx.url.trim_start_matches("http://");
        let (addr, path) = after.split_once('/').unwrap();
        let addr = addr.replace(&local_ip().unwrap().to_string(), "127.0.0.1");

        // Sin el código: 404.
        assert_eq!(http(&addr, b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").0, 404);
        let (code, page) = http(&addr, format!("GET /{path} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes());
        assert_eq!(code, 200);
        assert!(page.contains("Elegir archivos"));

        let body = b"hola desde el movil";
        let req = format!("POST /{path}/subir?nombre=..%2F..%2Fa%C3%B1o.txt HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
        let mut full = req.into_bytes();
        full.extend_from_slice(body);
        let (code, resp) = http(&addr, &full);
        assert_eq!(code, 200, "{resp}");
        assert!(resp.contains("\"ok\":true"), "{resp}");
        assert_eq!(std::fs::read_to_string(d.join("año.txt")).unwrap(), "hola desde el movil");
        // El mismo nombre otra vez no pisa.
        let (_, resp) = http(&addr, &full);
        assert!(resp.contains("año (2).txt"), "{resp}");
        // Del PC al teléfono.
        rx.shared.lock().unwrap().push(d.join("año.txt"));
        let (_, list) = http(&addr, format!("GET /{path}/lista HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes());
        assert!(list.contains("\"nombre\":\"año.txt\""), "{list}");
        let (code, file) = http(&addr, format!("GET /{path}/bajar/0 HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes());
        assert_eq!(code, 200);
        assert!(file.ends_with("hola desde el movil"), "{file}");
        assert_eq!(http(&addr, format!("GET /{path}/bajar/7 HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").as_bytes()).0, 404);
        let ev = rx.events.lock().unwrap();
        assert_eq!(ev.len(), 2);
        assert!(ev.iter().all(|e| e.done && e.error.is_none()));
        drop(ev);
        drop(rx);
        let _ = std::fs::remove_dir_all(&d);
    }
}
