//! Proyectos de código: reconocer una carpeta de proyecto, abrirla en el editor y preguntar a Git
//! su estado y sus cambios (con el `git` instalado, sin ventana de consola).

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const NO_WINDOW: u32 = 0x0800_0000;

/// Lo que delata un proyecto, con el nombre que se enseña.
const MARKERS: &[(&str, &str)] = &[
    ("Cargo.toml", "Rust"),
    ("package.json", "Node.js"),
    ("pyproject.toml", "Python"),
    ("requirements.txt", "Python"),
    ("go.mod", "Go"),
    ("pom.xml", "Java"),
    ("build.gradle", "Gradle"),
    ("build.gradle.kts", "Gradle"),
    ("composer.json", "PHP"),
    ("Gemfile", "Ruby"),
    ("CMakeLists.txt", "C/C++"),
    ("pubspec.yaml", "Flutter"),
    ("project.godot", "Godot"),
    ("default.project.json", "Roblox"),
    (".git", "Git"),
];

/// Si `dir` es la raíz de un proyecto: de qué tipo («Rust», «Node.js»…).
pub fn project_kind(dir: &Path) -> Option<&'static str> {
    if !dir.is_dir() {
        return None;
    }
    for (m, kind) in MARKERS {
        if dir.join(m).exists() {
            return Some(kind);
        }
    }
    // Soluciones de Visual Studio y proyectos de Unity.
    if dir.join("Assets").is_dir() && dir.join("ProjectSettings").is_dir() {
        return Some("Unity");
    }
    let sln = std::fs::read_dir(dir).ok()?.flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".sln"));
    sln.then_some(".NET")
}

/// La raíz del repositorio Git que contiene `dir` (subiendo carpetas).
pub fn git_root(dir: &Path) -> Option<PathBuf> {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if d.join(".git").exists() {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).creation_flags(NO_WINDOW).output().map_err(|_| "Git no está instalado (o no está en el PATH)".to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[derive(Clone, Debug, Default)]
pub struct GitStatus {
    pub root: PathBuf,
    pub branch: String,
    /// Por delante / por detrás de la rama remota.
    pub ahead: u32,
    pub behind: u32,
    /// (código de dos letras de `git status --short`, ruta relativa).
    pub files: Vec<(String, String)>,
    pub last_commit: String,
}

pub fn status(dir: &Path) -> Result<GitStatus, String> {
    let root = git_root(dir).ok_or("Esta carpeta no está en un repositorio Git")?;
    let s = git(&root, &["status", "--porcelain=v1", "-b", "-uall"])?;
    let mut st = GitStatus { root: root.clone(), ..Default::default() };
    for line in s.lines() {
        if let Some(b) = line.strip_prefix("## ") {
            let (name, rest) = b.split_once("...").map(|(n, r)| (n, r)).unwrap_or((b, ""));
            st.branch = name.trim_start_matches("No commits yet on ").to_string();
            if let Some(i) = rest.find('[') {
                let info = &rest[i + 1..rest.len().saturating_sub(1)];
                for part in info.split(", ") {
                    if let Some(n) = part.strip_prefix("ahead ") {
                        st.ahead = n.parse().unwrap_or(0);
                    } else if let Some(n) = part.strip_prefix("behind ") {
                        st.behind = n.parse().unwrap_or(0);
                    }
                }
            }
        } else if line.len() > 3 {
            st.files.push((line[..2].to_string(), line[3..].trim_matches('"').to_string()));
        }
    }
    st.last_commit = git(&root, &["log", "-1", "--date=format-local:%d/%m/%Y %H:%M", "--format=%h · %s · %cd"]).map(|s| s.trim().to_string()).unwrap_or_default();
    Ok(st)
}

/// Los cambios sin confirmar (lo preparado y lo no preparado) como un diff unificado, y los
/// archivos nuevos que Git aún no sigue. Recortado si es enorme.
pub fn diff(dir: &Path) -> Result<String, String> {
    let root = git_root(dir).ok_or("Esta carpeta no está en un repositorio Git")?;
    let mut d = git(&root, &["diff", "--no-color", "--no-ext-diff", "HEAD"]).or_else(|_| git(&root, &["diff", "--no-color", "--no-ext-diff"]))?;
    let new = git(&root, &["ls-files", "--others", "--exclude-standard"]).unwrap_or_default();
    if !new.trim().is_empty() {
        d.push_str("\n# Archivos nuevos (sin seguir):\n");
        for l in new.lines() {
            d.push_str(&format!("+++ {l}\n"));
        }
    }
    const MAX: usize = 400_000;
    if d.len() > MAX {
        let mut cut = MAX;
        while !d.is_char_boundary(cut) {
            cut -= 1;
        }
        d.truncate(cut);
        d.push_str("\n… (recortado: hay más cambios)\n");
    }
    Ok(d)
}

/// El editor de código instalado (VS Code, Cursor, VSCodium, Zed…), buscándolo en el PATH como
/// haría la consola. Devuelve el ejecutable de verdad (no el `.cmd`, que abriría una consola).
pub fn find_editor() -> Option<(PathBuf, &'static str)> {
    let path = std::env::var_os("PATH")?;
    for (cmd, exe, name) in [("code.cmd", "Code.exe", "VS Code"), ("cursor.cmd", "Cursor.exe", "Cursor"), ("codium.cmd", "VSCodium.exe", "VSCodium"), ("zed.exe", "zed.exe", "Zed")] {
        for dir in std::env::split_paths(&path) {
            let c = dir.join(cmd);
            if !c.is_file() {
                continue;
            }
            // El .cmd vive en `bin\` (o en `resources\app\bin\`): el .exe, unas carpetas arriba.
            let mut up = Some(dir.as_path());
            for _ in 0..4 {
                let Some(d) = up else { break };
                if d.join(exe).is_file() {
                    return Some((d.join(exe), name));
                }
                up = d.parent();
            }
            return Some((c, name));
        }
    }
    None
}

/// Abre `path` (carpeta o archivo) en el editor. Devuelve su nombre.
pub fn open_in_editor(path: &Path) -> Result<&'static str, String> {
    let (exe, name) = find_editor().ok_or("No se encontró ningún editor de código (VS Code, Cursor…) en el PATH")?;
    let mut c = if exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("cmd")) {
        let mut c = Command::new("cmd");
        c.arg("/c").arg(&exe);
        c
    } else {
        Command::new(&exe)
    };
    c.arg(path).creation_flags(NO_WINDOW).spawn().map_err(|e| e.to_string())?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_repo() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_eq!(project_kind(here), Some("Rust"));
        assert!(project_kind(&here.join("src")).is_none());
        assert_eq!(git_root(&here.join("src/win")).as_deref(), Some(here));
        // Con Git instalado: la rama y el último commit salen.
        if let Ok(s) = status(here) {
            assert!(!s.branch.is_empty());
            assert!(diff(here).is_ok());
        }
    }
}
