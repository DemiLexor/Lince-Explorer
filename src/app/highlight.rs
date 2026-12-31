//! Colores para el código en la vista previa: palabras clave, cadenas, comentarios, números,
//! tipos y etiquetas (HTML/XML). Un resaltador sencillo y rápido para unas 40 extensiones; no
//! analiza el lenguaje, solo reconoce lo que se ve a simple vista (como el Quick Look de macOS).

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Lang {
    CLike,
    Rust,
    Python,
    Shell,
    PowerShell,
    Batch,
    Sql,
    Lua,
    Markup,
    Json,
    Css,
    Ini,
    Yaml,
}

pub fn lang_of(ext: &str) -> Option<Lang> {
    Some(match ext {
        "rs" => Lang::Rust,
        "c" | "h" | "cpp" | "hpp" | "cc" | "cxx" | "cs" | "java" | "kt" | "go" | "js" | "jsx" | "ts" | "tsx" | "swift" | "php" | "gradle" | "dart" | "scala" => Lang::CLike,
        "py" | "rb" => Lang::Python,
        "sh" | "bash" | "zsh" | "env" | "gitignore" | "properties" => Lang::Shell,
        "ps1" | "psm1" => Lang::PowerShell,
        "bat" | "cmd" => Lang::Batch,
        "sql" => Lang::Sql,
        "lua" => Lang::Lua,
        "html" | "htm" | "xml" | "svg" | "xaml" | "csproj" | "vcxproj" | "plist" => Lang::Markup,
        "json" | "lock" => Lang::Json,
        "css" | "scss" | "less" => Lang::Css,
        "ini" | "cfg" | "conf" | "toml" | "reg" => Lang::Ini,
        "yaml" | "yml" => Lang::Yaml,
        _ => return None,
    })
}

const KW_C: &[&str] = &[
    "abstract", "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "delete", "do", "else", "enum", "export", "extends", "false", "final",
    "finally", "for", "func", "function", "go", "if", "implements", "import", "in", "instanceof", "interface", "let", "namespace", "new", "null", "nil", "override", "package",
    "private", "protected", "public", "readonly", "return", "static", "struct", "super", "switch", "this", "throw", "throws", "true", "try", "typeof", "using", "var", "virtual",
    "void", "while", "yield", "int", "char", "float", "double", "long", "short", "unsigned", "bool", "boolean", "string", "auto", "template", "typename", "include", "define",
    "val", "fun", "when", "object", "defer", "chan", "map", "range", "type", "undefined", "of", "from", "as", "is", "echo", "foreach", "def", "nullptr", "sizeof", "goto",
];
const KW_RUST: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "Some", "None", "Ok", "Err",
];
const KW_PY: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "False", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try", "while", "with", "yield", "self", "end", "module", "require", "puts",
    "unless", "then", "do", "nil", "begin", "rescue", "ensure",
];
const KW_SH: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac", "in", "function", "return", "export", "local", "readonly", "echo", "exit",
    "source", "set", "unset", "shift", "true", "false",
];
const KW_PS: &[&str] = &[
    "begin", "break", "catch", "class", "continue", "data", "do", "dynamicparam", "else", "elseif", "end", "exit", "filter", "finally", "for", "foreach", "from", "function",
    "if", "in", "param", "process", "return", "switch", "throw", "trap", "try", "until", "using", "while", "true", "false", "null",
];
const KW_BAT: &[&str] = &["echo", "set", "if", "else", "goto", "call", "exit", "for", "in", "do", "not", "exist", "defined", "setlocal", "endlocal", "rem", "pause", "shift", "start"];
const KW_SQL: &[&str] = &[
    "select", "from", "where", "insert", "into", "values", "update", "set", "delete", "create", "table", "drop", "alter", "index", "join", "left", "right", "inner", "outer",
    "on", "group", "by", "order", "having", "limit", "and", "or", "not", "null", "as", "distinct", "union", "all", "primary", "key", "foreign", "references", "default",
    "integer", "text", "varchar", "is", "in", "exists", "case", "when", "then", "else", "end", "begin", "commit", "view", "with",
];
const KW_LUA: &[&str] = &["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"];
const KW_LIT: &[&str] = &["true", "false", "null", "yes", "no", "on", "off"];

struct Rules {
    keywords: &'static [&'static str],
    /// Las palabras clave no distinguen mayúsculas (SQL, Batch, PowerShell).
    any_case: bool,
    line: &'static [&'static str],
    block: Option<(&'static str, &'static str)>,
    /// Comillas simples como cadena (en Rust son vidas o caracteres sueltos).
    single_quote: bool,
    backtick: bool,
}

fn rules(lang: Lang) -> Rules {
    let r = |keywords, any_case, line, block, single_quote, backtick| Rules { keywords, any_case, line, block, single_quote, backtick };
    match lang {
        Lang::CLike => r(KW_C, false, &["//"][..], Some(("/*", "*/")), true, true),
        Lang::Rust => r(KW_RUST, false, &["//"], Some(("/*", "*/")), false, false),
        Lang::Python => r(KW_PY, false, &["#"], Some(("\"\"\"", "\"\"\"")), true, false),
        Lang::Shell => r(KW_SH, false, &["#"], None, true, true),
        Lang::PowerShell => r(KW_PS, true, &["#"], Some(("<#", "#>")), true, false),
        Lang::Batch => r(KW_BAT, true, &["::", "rem ", "REM "], None, false, false),
        Lang::Sql => r(KW_SQL, true, &["--"], Some(("/*", "*/")), true, false),
        Lang::Lua => r(KW_LUA, false, &["--"], Some(("--[[", "]]")), true, false),
        Lang::Markup => r(&[], false, &[], Some(("<!--", "-->")), true, false),
        Lang::Json => r(KW_LIT, false, &["//"], None, false, false),
        Lang::Css => r(&["important", "media", "import", "keyframes", "from", "to"], false, &["//"], Some(("/*", "*/")), true, false),
        Lang::Ini => r(KW_LIT, true, &["#", ";"], None, true, false),
        Lang::Yaml => r(KW_LIT, true, &["#"], None, true, false),
    }
}

pub struct Colors {
    pub text: Color32,
    pub keyword: Color32,
    pub string: Color32,
    pub comment: Color32,
    pub number: Color32,
    pub kind: Color32,
    pub tag: Color32,
}

impl Colors {
    /// Los de Xcode, claros u oscuros.
    pub fn new(dark: bool, text: Color32) -> Colors {
        if dark {
            Colors {
                text,
                keyword: Color32::from_rgb(252, 95, 163),
                string: Color32::from_rgb(252, 106, 93),
                comment: Color32::from_rgb(127, 140, 152),
                number: Color32::from_rgb(208, 191, 105),
                kind: Color32::from_rgb(93, 216, 255),
                tag: Color32::from_rgb(65, 161, 192),
            }
        } else {
            Colors {
                text,
                keyword: Color32::from_rgb(155, 35, 147),
                string: Color32::from_rgb(196, 26, 22),
                comment: Color32::from_rgb(93, 108, 121),
                number: Color32::from_rgb(28, 0, 207),
                kind: Color32::from_rgb(11, 79, 121),
                tag: Color32::from_rgb(57, 0, 160),
            }
        }
    }
}

/// Trozos (inicio, fin, color) que cubren todo el texto.
pub fn spans(text: &str, lang: Lang, c: &Colors) -> Vec<(usize, usize, Color32)> {
    let r = rules(lang);
    let b = text.as_bytes();
    let mut out: Vec<(usize, usize, Color32)> = Vec::new();
    let mut push = |s: usize, e: usize, col: Color32| {
        if e <= s {
            return;
        }
        match out.last_mut() {
            Some(l) if l.2 == col && l.1 == s => l.1 = e,
            _ => out.push((s, e, col)),
        }
    };
    let mut i = 0;
    let mut line_start = true;
    // En YAML/INI/JSON lo de antes de «:» o «=» es una clave.
    let keyish = matches!(lang, Lang::Json | Lang::Ini | Lang::Yaml);
    while i < b.len() {
        let rest = &text[i..];
        let ch = b[i];
        if ch == b'\n' {
            push(i, i + 1, c.text);
            i += 1;
            line_start = true;
            continue;
        }
        if let Some((open, close)) = r.block
            && rest.starts_with(open)
        {
            let end = rest[open.len()..].find(close).map_or(b.len(), |k| i + open.len() + k + close.len());
            push(i, end, c.comment);
            i = end;
            continue;
        }
        let at_line = line_start || lang != Lang::Batch;
        if at_line && r.line.iter().any(|l| rest.starts_with(l) || (r.any_case && rest.len() >= l.len() && rest.is_char_boundary(l.len()) && rest[..l.len()].eq_ignore_ascii_case(l))) {
            let end = rest.find('\n').map_or(b.len(), |k| i + k);
            push(i, end, c.comment);
            i = end;
            continue;
        }
        if lang == Lang::Ini && line_start && ch == b'[' {
            let end = rest.find('\n').map_or(b.len(), |k| i + k);
            push(i, end, c.keyword);
            i = end;
            continue;
        }
        if ch == b'"' || (ch == b'\'' && r.single_quote) || (ch == b'`' && r.backtick) {
            let mut j = i + 1;
            while j < b.len() && b[j] != ch && (b[j] != b'\n' || ch == b'`') {
                j += if b[j] == b'\\' && lang != Lang::Batch { 2 } else { 1 };
            }
            let end = if j < b.len() && b[j] == b'\n' { j } else { (j + 1).min(b.len()) };
            let key = keyish && text[end..].trim_start_matches([' ', '\t']).starts_with(':');
            push(i, end, if key { c.kind } else { c.string });
            i = end;
            line_start = false;
            continue;
        }
        if lang == Lang::Markup && ch == b'<' {
            let mut j = i + 1;
            while j < b.len() && (b[j] == b'/' || b[j] == b'?' || b[j] == b'!') {
                j += 1;
            }
            while j < b.len() && (b[j].is_ascii_alphanumeric() || matches!(b[j], b'-' | b'_' | b':' | b'.')) {
                j += 1;
            }
            push(i, j, c.tag);
            i = j;
            line_start = false;
            continue;
        }
        if ch.is_ascii_digit() {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'.' || b[j] == b'_') {
                j += 1;
            }
            push(i, j, c.number);
            i = j;
            line_start = false;
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == b'_' || ch == b'$' || ch == b'@' || ch == b'#' || ch >= 0x80 {
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b'-' && matches!(lang, Lang::Css | Lang::Markup | Lang::PowerShell | Lang::Yaml | Lang::Ini) || b[j] >= 0x80) {
                j += 1;
            }
            while !text.is_char_boundary(j) {
                j += 1;
            }
            let word = &text[i..j];
            let bare = word.trim_start_matches(['$', '@', '#']);
            let is_kw = r.keywords.iter().any(|k| if r.any_case { k.eq_ignore_ascii_case(bare) } else { *k == bare });
            let next = text[j..].trim_start_matches([' ', '\t']);
            let col = if keyish && line_start && (next.starts_with(':') || next.starts_with('=')) {
                c.kind
            } else if is_kw {
                c.keyword
            } else if word.starts_with(['$', '@']) && matches!(lang, Lang::Shell | Lang::PowerShell | Lang::Batch | Lang::CLike) {
                c.kind
            } else if lang == Lang::Css && next.starts_with(':') {
                c.kind
            } else if word.starts_with('#') && lang == Lang::CLike {
                c.keyword
            } else if bare.chars().next().is_some_and(|f| f.is_uppercase()) && bare.chars().any(|x| x.is_lowercase()) && !matches!(lang, Lang::Markup | Lang::Ini | Lang::Yaml) {
                c.kind
            } else {
                c.text
            };
            push(i, j, col);
            i = j;
            line_start = false;
            continue;
        }
        let mut j = i + 1;
        while !text.is_char_boundary(j) {
            j += 1;
        }
        if !(ch == b' ' || ch == b'\t') {
            line_start = false;
        }
        push(i, j, c.text);
        i = j;
    }
    out
}

pub fn layout(text: &str, lang: Lang, font: FontId, c: &Colors) -> LayoutJob {
    let mut job = LayoutJob::default();
    for (s, e, col) in spans(text, lang, c) {
        job.append(&text[s..e], 0.0, TextFormat::simple(font.clone(), col));
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str, lang: Lang) -> Vec<(String, &'static str)> {
        let c = Colors::new(false, Color32::BLACK);
        spans(text, lang, &c)
            .into_iter()
            .filter(|s| s.2 != c.text)
            .map(|(s, e, col)| {
                let k = if col == c.keyword { "kw" } else if col == c.string { "str" } else if col == c.comment { "com" } else if col == c.number { "num" } else if col == c.tag { "tag" } else { "type" };
                (text[s..e].to_string(), k)
            })
            .collect()
    }

    #[test]
    fn colorea_rust() {
        let k = kinds("pub fn main() { let s = \"hola // no\"; // nota\n let n = 42; Vec::new() }", Lang::Rust);
        assert!(k.contains(&("pub".into(), "kw")));
        assert!(k.contains(&("\"hola // no\"".into(), "str")));
        assert!(k.contains(&("// nota".into(), "com")));
        assert!(k.contains(&("42".into(), "num")));
        assert!(k.contains(&("Vec".into(), "type")));
    }

    #[test]
    fn colorea_json_html_y_texto_raro() {
        let k = kinds("{\"clave\": \"valor\", \"n\": 3, \"ok\": true}", Lang::Json);
        assert!(k.contains(&("\"clave\"".into(), "type")));
        assert!(k.contains(&("\"valor\"".into(), "str")));
        assert!(k.contains(&("true".into(), "kw")));
        let k = kinds("<div class=\"a\"><!-- c --></div>", Lang::Markup);
        assert!(k.contains(&("<div".into(), "tag")));
        assert!(k.contains(&("<!-- c -->".into(), "com")));
        // Acentos, comillas sin cerrar y emojis no rompen nada.
        for l in [Lang::CLike, Lang::Python, Lang::Sql, Lang::Batch, Lang::Ini, Lang::Css] {
            let t = "ñandú \"sin cerrar\n'x 😀 /* abierto";
            let s = spans(t, l, &Colors::new(true, Color32::WHITE));
            assert_eq!(s.last().unwrap().1, t.len());
            assert!(s.windows(2).all(|w| w[0].1 == w[1].0));
        }
    }
}

#[derive(Default)]
struct Highlighter;

impl egui::cache::ComputerMut<(&str, Lang, bool, u32, Color32), LayoutJob> for Highlighter {
    fn compute(&mut self, (text, lang, dark, size, color): (&str, Lang, bool, u32, Color32)) -> LayoutJob {
        layout(text, lang, FontId::monospace(f32::from_bits(size)), &Colors::new(dark, color))
    }
}

/// El texto ya coloreado, calculado una sola vez mientras se siga enseñando.
pub fn cached(ctx: &egui::Context, text: &str, lang: Lang, dark: bool, size: f32, color: Color32) -> LayoutJob {
    ctx.memory_mut(|m| m.caches.cache::<egui::cache::FrameCache<LayoutJob, Highlighter>>().get((text, lang, dark, size.to_bits(), color)).clone())
}
