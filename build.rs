use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const BLOCK_SIZE: usize = 16;

fn build_front_coded_dict(src: &Path, dst: &Path, lowercase: bool) {
    println!("cargo:rerun-if-changed={}", src.display());

    let raw = fs::read_to_string(src).unwrap_or_default();
    let mut words: Vec<String> = raw
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            if lowercase {
                l.to_ascii_lowercase()
            } else {
                l.to_string()
            }
        })
        .filter(|w| {
            let len = w.chars().count();
            (2..=32).contains(&len) && w.len() <= 120
        })
        .collect();

    words.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    words.dedup();

    let word_count = words.len() as u32;
    let block_count = words.len().div_ceil(BLOCK_SIZE) as u32;

    let mut offsets: Vec<u32> = Vec::with_capacity(block_count as usize);
    let mut blocks_data: Vec<u8> = Vec::with_capacity(words.len() * 10);

    for chunk in words.chunks(BLOCK_SIZE) {
        offsets.push(blocks_data.len() as u32);
        let mut prev: &[u8] = &[];
        for (i, word) in chunk.iter().enumerate() {
            let b = word.as_bytes();
            let prefix_len = if i == 0 {
                0
            } else {
                let mut k = 0usize;
                let lim = prev.len().min(b.len()).min(255);
                while k < lim && prev[k] == b[k] {
                    k += 1;
                }
                k
            };
            let suffix = &b[prefix_len..];
            let suffix_len = suffix.len().min(255);
            blocks_data.push(prefix_len as u8);
            blocks_data.push(suffix_len as u8);
            blocks_data.extend_from_slice(&suffix[..suffix_len]);
            prev = b;
        }
    }

    let mut out = Vec::with_capacity(8 + offsets.len() * 4 + blocks_data.len());
    out.extend_from_slice(&word_count.to_le_bytes());
    out.extend_from_slice(&block_count.to_le_bytes());
    for off in &offsets {
        out.extend_from_slice(&off.to_le_bytes());
    }
    out.extend_from_slice(&blocks_data);

    fs::write(dst, out).expect("failed to write compiled dictionary");
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));

    build_front_coded_dict(
        Path::new("dict/source_th.txt"),
        &out_dir.join("dict_th.bin"),
        false,
    );
    build_front_coded_dict(
        Path::new("dict/source_en.txt"),
        &out_dir.join("dict_en.bin"),
        true,
    );

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        if Path::new("assets/sls_active.ico").exists() {
            println!("cargo:rerun-if-changed=assets/sls_active.ico");
            res.set_icon("assets/sls_active.ico");
        }
        res.set("ProductName", "Smart Lang Switcher");
        res.set(
            "FileDescription",
            "Smart Lang Switcher — Zero-Switch TH↔EN with Pre-Screen Shield",
        );
        res.set("CompanyName", "");
        res.set("LegalCopyright", "© 2026 นายอิสมาแอล อุสนุน");
        res.set("OriginalFilename", "sls.exe");
        res.set("InternalName", "sls");
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="SmartLangSwitcher" type="win32"/>
  <description>Smart Lang Switcher TH-EN</description>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#,
        );
        if let Err(err) = res.compile() {
            println!("cargo:warning=winresource compile skipped: {err}");
        }
    }
}
