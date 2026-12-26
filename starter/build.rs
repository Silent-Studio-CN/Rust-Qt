use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=RUST_QT_DIR");
    println!("cargo:rerun-if-env-changed=WEBTOOL_QT_DIR");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "macos" { return; }

    let mut qt: Option<PathBuf> = None;
    for var in ["RUST_QT_DIR", "WEBTOOL_QT_DIR"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() { qt = Some(PathBuf::from(v)); break; }
        }
    }
    if qt.is_none() {
        if let Ok(home) = std::env::var("HOME") {
            for p in [
                PathBuf::from(&home).join("Qt/6.11.2/macos"),
                PathBuf::from(&home).join(".local/Qt/6.11.2/macos"),
            ] {
                if p.is_dir() { qt = Some(p); break; }
            }
        }
    }
    if let Some(qt) = qt {
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", qt.join("lib").display());
    }
}
