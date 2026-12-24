use crate::config::Lang;
use crate::core::dict::Dictionary;
use std::collections::HashSet;

pub const DEFAULT_WHITELIST: &[&str] = &[
    "ok",
    "fmt",
    "dbg",
    "ctx",
    "req",
    "res",
    "buf",
    "ptr",
    "mut",
    "pub",
    "std",
    "vec",
    "npm",
    "npx",
    "wsl",
    "mkdir",
    "rmdir",
    "grep",
    "scp",
    "rsync",
    "chmod",
    "chown",
    "htop",
    "curl",
    "awk",
    "sed",
    "kubectl",
    "pytest",
    "cmake",
    "cargo",
    "rustc",
    "nvme",
    "pcie",
    "llvm",
    "wasm",
    "simd",
    "cuda",
    "uuid",
    "uefi",
    "bios",
    "dhcp",
    "smtp",
    "imap",
    "ldap",
    "oidc",
    "cors",
    "csrf",
    "xss",
    "utf8",
    "eol",
    "eof",
    "grpc",
    "msvc",
    "amd64",
    "arm64",
    "aarch64",
    "x86",
    "x64",
    "tui",
    "err",
    "fb",
    "ig",
    "dm",
    "rt",
    "gg",
    "wp",
    "np",
    "ty",
    "thx",
    "pls",
    "plz",
    "btw",
    "fyi",
    "brb",
    "idk",
    "tbh",
    "imo",
    "afk",
    "asap",
    "api",
    "sdk",
    "cli",
    "gui",
    "cmd",
    "pwd",
    "src",
    "txt",
    "css",
    "pdf",
    "png",
    "jpg",
    "jpeg",
    "gif",
    "svg",
    "mp3",
    "mp4",
    "php",
    "sql",
    "xml",
    "yml",
    "yaml",
    "csv",
    "ssh",
    "ftp",
    "dns",
    "vpn",
    "ssl",
    "tls",
    "jwt",
    "url",
    "uri",
    "usb",
    "cpu",
    "gpu",
    "ram",
    "ssd",
    "hdd",
    "os",
    "ui",
    "ux",
    "qa",
    "pr",
    "mr",
    "ms",
    "dr",
    "hr",
    "pm",
    "am",
    "km",
    "cm",
    "mm",
    "kg",
    "mg",
    "gb",
    "mb",
    "kb",
    "tb",
    "hz",
    "khz",
    "mhz",
    "ghz",
    "db",
    "id",
    "fn",
    "cb",
    "msg",
    "cfg",
    "tmp",
    "dir",
    "lib",
    "pkg",
    "env",
    "str",
    "int",
    "obj",
    "btn",
    "img",
    "nav",
    "div",
    "www",
    "com",
    "org",
    "net",
    "edu",
    "gov",
    "exe",
    "dll",
    "bat",
    "ps1",
    "py",
    "js",
    "ts",
    "jsx",
    "tsx",
    "html",
    "rs",
    "toml",
    "md",
    "555",
    "5555",
    "55555",
    "กทม",
    "จขกท",
    "ปปช",
    "รพ",
    "มช",
    "มข",
    "มอ",
    "จุฬา",
    "พศ",
    "คศ",
    "นส",
    "ดร",
    "นพ",
    "พญ",
    "บจก",
    "หจก",
    "ตลก",
    "อสม",
    "สสอ",
    "สสจ",
    "รพสต",
];

pub const TH_EN_COLLISIONS: &[&str] = &[
    "me", "so", "do", "go", "if", "it", "is", "to", "or", "up", "my", "am", "cat", "man", "he",
    "in", "on", "no", "we", "be", "an", "as", "at", "of",
];

pub const EN_BAD_INITIALS: &[&str] = &[
    "iy", "dl", "dk", "dy", "df", "dv", "dg", "fx", "fh", "fj", "fk", "fm", "fn", "fv", "fw", "fy",
    "gx", "gj", "gk", "gv", "gw", "hg", "hj", "hk", "hl", "hm", "hn", "hp", "hv", "hw", "hx", "jf",
    "jg", "jh", "jk", "jl", "jm", "jn", "jp", "jt", "jv", "jw", "jx", "jy", "kd", "kf", "kg", "kj",
    "kk", "km", "kp", "kt", "kv", "kw", "kx", "ky", "lb", "lc", "ld", "lf", "lg", "lh", "lj", "lk",
    "ll", "lm", "ln", "lp", "lq", "lr", "ls", "lt", "lv", "lw", "lx", "lz", "mf", "mg", "mh", "mj",
    "mk", "ml", "mn", "mp", "mq", "mt", "mv", "mw", "mx", "mz", "nf", "ng", "nh", "nj", "nk", "nl",
    "nm", "nn", "np", "nq", "nr", "ns", "nt", "nv", "nw", "nx", "nz", "pd", "pf", "pg", "pj", "pk",
    "pm", "pn", "pq", "pv", "pw", "px", "qd", "qf", "qg", "qh", "qj", "qk", "ql", "qm", "qn", "qp",
    "qr", "qs", "qt", "qv", "qw", "qx", "qy", "qz", "rb", "rc", "rd", "rf", "rg", "rj", "rk", "rl",
    "rm", "rn", "rp", "rq", "rr", "rs", "rt", "rv", "rw", "rx", "ry", "rz", "sd", "sf", "sg", "sj",
    "sr", "sv", "sx", "sz", "td", "tf", "tg", "tj", "tk", "tl", "tn", "tp", "tq", "tv", "tx", "tz",
    "vb", "vc", "vd", "vf", "vg", "vh", "vj", "vk", "vl", "vm", "vn", "vp", "vq", "vr", "vs", "vt",
    "vv", "vw", "vx", "vy", "vz", "wb", "wc", "wd", "wf", "wg", "wj", "wk", "wl", "wm", "wn", "wp",
    "wq", "wt", "wv", "wx", "wz", "xb", "xc", "xd", "xf", "xg", "xh", "xj", "xk", "xl", "xm", "xn",
    "xp", "xq", "xr", "xs", "xt", "xv", "xw", "xx", "xz", "yb", "yc", "yd", "yf", "yg", "yh", "yj",
    "yk", "yl", "ym", "yn", "yp", "yq", "yr", "ys", "yt", "yv", "yw", "yx", "yz", "zb", "zc", "zd",
    "zf", "zg", "zh", "zj", "zk", "zl", "zm", "zn", "zp", "zq", "zr", "zs", "zt", "zv", "zw", "zx",
    "zy", "zz", "bd", "bf", "bg", "bh", "bj", "bk", "bm", "bn", "bp", "bq", "bt", "bv", "bw", "bx",
    "bz", "cb", "cd", "cf", "cg", "cj", "ck", "cm", "cn", "cp", "cq", "cs", "ct", "cv", "cw", "cx",
    "cz", "db", "dc", "dd", "dh", "dj", "dm", "dn", "dp", "dq", "dt", "dx", "dz", "fb", "fc", "fd",
    "fg", "fp", "fq", "fs", "ft", "fz", "gb", "gc", "gd", "gf", "gg", "gp", "gq", "gs", "gt", "gz",
    "hb", "hc", "hd", "hf", "hh", "hs", "ht", "hz", "jb", "jc", "jd", "jj", "js", "jz",
];

pub const EN_BAD_BIGRAMS: &[&str] = &[
    "vx", "vw", "vq", "vj", "vk", "vf", "vg", "vm", "vp", "vt", "vz", "vb", "qx", "qz", "qj", "qk",
    "qv", "qw", "qy", "qf", "qg", "qh", "qd", "qb", "xj", "xk", "xz", "xq", "xv", "xf", "xg", "xm",
    "xd", "xb", "jx", "jz", "jq", "jk", "jf", "jg", "jv", "jw", "jy", "jc", "jb", "jm", "jp", "jt",
    "zx", "zj", "zq", "zv", "zf", "zg", "zk", "zm", "zp", "zt", "zd", "zb", "wx", "wq", "wj", "wv",
    "wz", "wf", "wg", "wy", "wp", "hx", "hz", "hq", "hj", "hv", "hk", "hg", "hd", "hf", "hb", "fk",
    "fg", "fj", "fq", "fv", "fw", "fx", "fz", "fp", "fm", "fn", "fd", "gx", "gz", "gq", "gj", "gv",
    "gw", "gf", "gk", "dx", "dz", "dq", "dj", "dk", "df", "dg", "dv", "dp", "bx", "bz", "bq", "bj",
    "bk", "bf", "bg", "bv", "bw", "kx", "kz", "kq", "kj", "kv", "kf", "kg", "kd", "kb", "km", "kp",
    "px", "pz", "pq", "pj", "pv", "pf", "pg", "pd", "pb", "mx", "mz", "mq", "mj", "mv", "mf", "mg",
    "mw", "cx", "cz", "cq", "cj", "cv", "cw", "cf", "cg", "cb", "cd", "sx", "sz", "sq", "sj", "sv",
    "sf", "sg", "sd", "tx", "tz", "tq", "tj", "tv", "tf", "tg", "td", "iy", "oy", "uy", "ii", "uu",
    "aa", "yy", "dl", "yh", "yf", "yd", "yl", "yk", "yp", "yr", "yt", "yc", "yb", "ym",
];

pub fn build_whitelist(extra: &[String]) -> HashSet<String> {
    let mut set: HashSet<String> = DEFAULT_WHITELIST.iter().map(|s| s.to_string()).collect();
    for item in extra {
        let t = item.trim().to_ascii_lowercase();
        if !t.is_empty() {
            set.insert(t);
        }
    }
    set
}

pub fn is_number_or_equation(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_digit() || b".,:+-*/%=".contains(&b))
}

pub fn is_snake_case(s: &str) -> bool {
    let mut parts = s.split('_');
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty() || !first.as_bytes()[0].is_ascii_alphabetic() {
        return false;
    }
    if !first.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    let mut count = 1usize;
    for p in parts {
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return false;
        }
        count += 1;
    }
    count >= 2
}

pub fn is_tag_or_var(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() >= 2
        && (bytes[0] == b'#' || bytes[0] == b'$')
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

pub fn is_windows_drive_path(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

pub fn is_valid_camelcase(text: &str, dict: &Dictionary) -> bool {
    if text.len() < 5 || !text.is_ascii() || !text.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    let has_lower = text.bytes().any(|b| b.is_ascii_lowercase());
    let has_upper = text.bytes().any(|b| b.is_ascii_uppercase());
    if !has_lower || !has_upper {
        return false;
    }

    // Split into `[A-Z]?[a-z]+ | [A-Z]+(?=[A-Z]|$)` style parts
    let bytes = text.as_bytes();
    let mut parts: Vec<&str> = Vec::with_capacity(4);
    let mut i = 0usize;
    while i < bytes.len() {
        let start = i;
        if bytes[i].is_ascii_uppercase() {
            if i + 1 < bytes.len() && bytes[i + 1].is_ascii_lowercase() {
                i += 2;
                while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                    i += 1;
                }
            } else {
                i += 1;
                while i < bytes.len()
                    && bytes[i].is_ascii_uppercase()
                    && (i + 1 == bytes.len() || bytes[i + 1].is_ascii_uppercase())
                {
                    i += 1;
                }
            }
        } else {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                i += 1;
            }
        }
        parts.push(&text[start..i]);
    }
    if parts.len() < 2 {
        return false;
    }

    for p in parts {
        let pl = p.to_ascii_lowercase();
        if pl.len() == 1 {
            if !matches!(pl.as_str(), "a" | "i" | "x" | "y" | "z") {
                return false;
            }
            continue;
        }
        if dict.contains_en(&pl) {
            continue;
        }
        if !pl.bytes().any(|b| b"aeiouy".contains(&b)) {
            return false;
        }
        if pl.len() >= 2 && EN_BAD_INITIALS.contains(&&pl[..2]) {
            return false;
        }
        let pb = pl.as_bytes();
        for k in 0..pb.len().saturating_sub(1) {
            if let Ok(bg) = std::str::from_utf8(&pb[k..k + 2]) {
                if EN_BAD_BIGRAMS.contains(&bg) {
                    return false;
                }
            }
        }
    }
    true
}

pub fn is_slash_command(en_text: &str, dict: &Dictionary) -> bool {
    let Some(cmd) = en_text.strip_prefix('/') else {
        return false;
    };
    if cmd.len() < 3
        || !cmd
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return false;
    }
    let cmd_low = cmd.to_ascii_lowercase();
    if dict.contains_en(&cmd_low) {
        return true;
    }
    let parts: Vec<&str> = cmd_low
        .split(['-', '_'])
        .filter(|p| !p.is_empty())
        .collect();
    parts.len() >= 2 && parts.iter().all(|p| p.len() >= 2 && dict.contains_en(p))
}

pub fn code_guard_reason(
    en_text: &str,
    code_guard_enabled: bool,
    dict: &Dictionary,
) -> Option<&'static str> {
    if !code_guard_enabled {
        return None;
    }
    let low = en_text.to_ascii_lowercase();
    if low.contains("http:")
        || low.contains("https:")
        || low.contains("www.")
        || low.contains("://")
        || low.contains('@')
    {
        return Some("URL/Email");
    }
    if en_text.starts_with("./")
        || en_text.starts_with("../")
        || en_text.starts_with("--")
        || en_text.starts_with("0x")
        || en_text.starts_with("0X")
        || is_windows_drive_path(en_text)
    {
        return Some("Path/Flag/Hex");
    }
    if is_slash_command(en_text, dict) {
        return Some("SlashCmd");
    }
    if is_snake_case(en_text) {
        return Some("snake_case");
    }
    if is_tag_or_var(en_text) {
        return Some("Tag/Var");
    }
    if is_array_index(en_text) {
        return Some("ArrayIndex");
    }
    if is_valid_camelcase(en_text, dict) {
        return Some("camelCase");
    }
    None
}

/// Protect array/map indexing syntax like `result[0]`, `result[0];`, or `arr[i]`
/// without suppressing Thai-layout words such as `mflv[` or `[hko`.
pub fn is_array_index(s: &str) -> bool {
    let trimmed = s.trim_end_matches(&[';', ',', ')'][..]);
    let Some((base, rest)) = trimmed.split_once('[') else {
        return false;
    };
    let Some(idx) = rest.strip_suffix(']') else {
        return false;
    };
    !base.is_empty()
        && !idx.is_empty()
        && base
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
        && idx
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b':' || b == b'.')
}

/// Protect mixed-case technical acronyms with short lowercase suffixes/plurals,
/// e.g. `PCIe`, `NVMe`, `APIs`, `URLs`, `IDs`, `CPUs`, `SDKs`, `PDFs`, `WiFi`.
pub fn is_acronym_with_suffix(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 3 || b.len() > 10 || !b.iter().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    let upper_prefix = b.iter().take_while(|c| c.is_ascii_uppercase()).count();
    let lower_suffix = b.len() - upper_prefix;
    upper_prefix >= 2
        && (1..=2).contains(&lower_suffix)
        && b[upper_prefix..].iter().all(|c| c.is_ascii_lowercase())
}

/// Protect version tags while typing in EN mode, e.g. `v1.`, `v1.0.2`, `v2.1-beta.1`.
pub fn is_version_tag(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 3 || !matches!(b[0], b'v' | b'V') || !b[1].is_ascii_digit() {
        return false;
    }
    let mut has_dot = false;
    for &c in &b[1..] {
        if c == b'.' {
            has_dot = true;
        } else if !(c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
            return false;
        }
    }
    has_dot
}

/// Protect `host:port` / `localhost:8080` / `127.0.0.1:3000` in EN mode.
pub fn is_host_port(s: &str, dict: &Dictionary, whitelist: &HashSet<String>) -> bool {
    let Some((host, port)) = s.split_once(':') else {
        return false;
    };
    if host.len() < 2 || port.is_empty() || port.len() > 5 {
        return false;
    }
    if !port.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if host.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return host.contains('.');
    }
    let hl = host.to_ascii_lowercase();
    host.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        && (hl == "localhost"
            || host.contains('.')
            || dict.contains_en(&hl)
            || whitelist.contains(&hl))
}

/// Protect Rust/C++ scope resolution paths like `std::io`, `std::io::Result<()>`, `pkg::mod`.
pub fn is_scope_path(s: &str) -> bool {
    let Some((head, _tail)) = s.split_once("::") else {
        return false;
    };
    !head.is_empty() && head.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Protect platform/arch target triples like `x86_64-pc-windows-msvc` or `x86_64`.
pub fn is_target_or_arch_token(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    const ARCH_PREFIXES: &[&str] = &[
        "x86_64", "x86-64", "x86", "x64", "aarch64", "arm64", "i686", "i386", "win32", "win64",
        "sha256", "sha512", "utf8", "utf16",
    ];
    ARCH_PREFIXES.iter().any(|p| {
        low == *p
            || (low.starts_with(p)
                && matches!(low.as_bytes().get(p.len()), Some(b'-' | b'_' | b'.')))
    })
}

/// Protect dotted identifiers/filenames like `df.loc`, `obj.prop`, `config.toml`, `README.md`
/// in EN mode without suppressing Thai `ใ` words typed on EN layout.
pub fn is_dotted_identifier(s: &str, dict: &Dictionary, whitelist: &HashSet<String>) -> bool {
    let trimmed = s.trim_end_matches(&[';', ',', ')', ']'][..]);
    let base_before_bracket = trimmed.split('[').next().unwrap_or(trimmed);
    let base_before_paren = base_before_bracket
        .split('(')
        .next()
        .unwrap_or(base_before_bracket);
    let Some((left, right)) = base_before_paren.split_once('.') else {
        return false;
    };
    if left.len() < 2 || right.is_empty() {
        return false;
    }
    if !left.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !right
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
    {
        return false;
    }
    let ll = left.to_ascii_lowercase();
    let rl = right.to_ascii_lowercase();
    let left_ok = dict.contains_en(&ll)
        || whitelist.contains(&ll)
        || matches!(
            ll.as_str(),
            "df" | "arr"
                | "obj"
                | "pkg"
                | "mod"
                | "req"
                | "res"
                | "ctx"
                | "cfg"
                | "src"
                | "fs"
                | "io"
        );
    let right_ext = matches!(
        rl.rsplit('.').next().unwrap_or(""),
        "rs" | "py"
            | "js"
            | "ts"
            | "jsx"
            | "tsx"
            | "md"
            | "toml"
            | "yaml"
            | "yml"
            | "json"
            | "xml"
            | "html"
            | "css"
            | "txt"
            | "csv"
            | "pdf"
            | "png"
            | "jpg"
            | "svg"
            | "exe"
            | "dll"
            | "bat"
            | "ps1"
            | "sh"
            | "lock"
            | "log"
            | "cfg"
            | "ini"
            | "sql"
            | "go"
            | "java"
            | "cpp"
            | "hpp"
            | "c"
            | "h"
    );
    left_ok
        && (right_ext
            || !TH_EN_COLLISIONS.contains(&ll.as_str())
            || dict.contains_en(&rl)
            || dict.has_en_prefix(&rl))
}

/// Protect single-quoted string literals like `'col'`, `'col']`, `'id',` in EN mode.
pub fn is_single_quoted_literal(s: &str) -> bool {
    let trimmed = s.trim_end_matches(&[',', ';', ')', ']'][..]);
    let Some(inner) = trimmed
        .strip_prefix('\'')
        .and_then(|t| t.strip_suffix('\''))
    else {
        return false;
    };
    !inner.is_empty()
        && inner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

/// Protect relative POSIX/repo paths like `src/core/detector.rs` or `tests/real_world_stress.rs`.
pub fn is_relative_path(s: &str, dict: &Dictionary, whitelist: &HashSet<String>) -> bool {
    if !s.contains('/') || s.starts_with('/') {
        return false;
    }
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() < 2 || parts[0].len() < 2 {
        return false;
    }
    let first = parts[0].to_ascii_lowercase();
    let first_ok = dict.contains_en(&first)
        || whitelist.contains(&first)
        || matches!(
            first.as_str(),
            "src"
                | "lib"
                | "bin"
                | "doc"
                | "docs"
                | "tests"
                | "test"
                | "core"
                | "win32"
                | "app"
                | "pkg"
                | "cmd"
                | "scripts"
                | "assets"
                | "dict"
                | "dist"
                | "target"
                | "config"
        );
    if !first_ok {
        return false;
    }
    parts.iter().all(|p| {
        p.is_empty()
            || p.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
    })
}

pub fn should_ignore(
    en_text: &str,
    th_text: &str,
    whitelist: &HashSet<String>,
    code_guard_enabled: bool,
    dict: &Dictionary,
) -> Option<&'static str> {
    should_ignore_for_lang(
        en_text,
        th_text,
        Lang::En,
        whitelist,
        code_guard_enabled,
        dict,
    )
}

pub fn should_ignore_for_lang(
    en_text: &str,
    th_text: &str,
    current_lang: Lang,
    whitelist: &HashSet<String>,
    code_guard_enabled: bool,
    dict: &Dictionary,
) -> Option<&'static str> {
    if en_text.chars().count() < 2 {
        return Some("too_short");
    }
    if en_text.chars().any(char::is_whitespace) {
        return Some("has_space");
    }
    if is_number_or_equation(en_text) {
        return Some("number_or_eq");
    }
    let stripped_en = en_text
        .trim_end_matches(&['.', ',', ';', ':', '!', '?', ')', ']'][..])
        .to_ascii_lowercase();
    let en_low = en_text.to_ascii_lowercase();
    if whitelist.contains(th_text) {
        return Some("whitelist");
    }
    if current_lang == Lang::En && (whitelist.contains(&en_low) || whitelist.contains(&stripped_en))
    {
        return Some("whitelist");
    }
    if let Some(reason) = code_guard_reason(en_text, code_guard_enabled, dict) {
        return Some(reason);
    }
    if current_lang == Lang::En && code_guard_enabled && !dict.contains_th(th_text) {
        if is_acronym_with_suffix(en_text) {
            return Some("Acronym");
        }
        if is_version_tag(en_text) {
            return Some("Version");
        }
        if is_host_port(en_text, dict, whitelist) {
            return Some("HostPort");
        }
        if is_scope_path(en_text) {
            return Some("ScopePath");
        }
        if is_target_or_arch_token(en_text) {
            return Some("ArchToken");
        }
        if is_dotted_identifier(en_text, dict, whitelist) {
            return Some("DottedIdent");
        }
        if is_relative_path(en_text, dict, whitelist) {
            return Some("RelPath");
        }
        if is_single_quoted_literal(en_text) {
            return Some("QuotedLiteral");
        }
    }
    None
}

#[derive(Debug, Default)]
pub struct BurstGuard {
    fast_count: u32,
    suppressed_until_ms: u64,
}

impl BurstGuard {
    pub fn record_key(&mut self, enabled: bool, now_ms: u64, last_key_ms: u64) {
        if !enabled {
            self.fast_count = 0;
            self.suppressed_until_ms = 0;
            return;
        }
        let dt = if last_key_ms > 0 && now_ms >= last_key_ms {
            now_ms - last_key_ms
        } else {
            1000
        };
        if dt < 22 {
            self.fast_count += 1;
            if self.fast_count >= 4 {
                self.suppressed_until_ms = now_ms + 450;
            }
        } else {
            self.fast_count = 0;
        }
    }

    #[inline]
    pub fn is_suppressed(&self, now_ms: u64) -> bool {
        now_ms < self.suppressed_until_ms
    }
}
