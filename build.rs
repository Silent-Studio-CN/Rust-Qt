use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_QT_VERSION: &str = "6.11.2";
const MODULES: [&str; 4] = ["QtCore", "QtGui", "QtWidgets", "QtSvg"];

fn target_os() -> String {
    std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default()
}

fn version_from_path(path: &Path) -> Option<String> {
    for comp in path.components().rev() {
        let s = comp.as_os_str().to_string_lossy();
        if looks_like_version(&s) { return Some(s.to_string()); }
    }
    None
}
fn looks_like_version(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() < 2 || parts.len() > 3 { return false; }
    parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}
fn version_key(v: &str) -> Vec<u32> {
    v.split('.').filter_map(|p| p.parse::<u32>().ok()).collect()
}
fn qt_version(qt: &Path) -> Option<String> {
    if let Some(v) = version_from_path(qt) { return Some(v); }
    if let Ok(text) = fs::read_to_string(qt.join("mkspecs/qconfig.pri")) {
        for line in text.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix("QT_VERSION") {
                if let Some(v) = v.trim().strip_prefix('=') {
                    let v = v.trim().trim_matches('"');
                    if looks_like_version(v) { return Some(v.to_string()); }
                }
            }
        }
    }
    None
}
fn read_support_file(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| {
        panic!("cannot read Qt support list '{}': {e}\nSet RUST_QT_SUPPORT_FILE to a readable support list file.", path.display())
    });
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if !line.is_empty() { out.push(line.to_string()); }
    }
    out
}

fn scan_qt_installations() -> Vec<(PathBuf, String)> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let os = target_os();
    if os == "macos" {
        if let Ok(home) = std::env::var("HOME") {
            roots.push(PathBuf::from(&home).join("Qt"));
            roots.push(PathBuf::from(&home).join(".local/Qt"));
        }
    } else if os == "windows" {
        roots.push(PathBuf::from("D:/Qt"));
        roots.push(PathBuf::from("C:/Qt"));
        for key in ["USERPROFILE", "HOME"] {
            if let Ok(home) = std::env::var(key) { roots.push(PathBuf::from(home).join("Qt")); }
        }
    }
    let subdir = if os == "macos" { "macos" } else { "msvc2022_64" };
    let mut found: Vec<(PathBuf, String)> = Vec::new();
    for root in roots {
        let rd = match fs::read_dir(&root) { Ok(rd) => rd, Err(_) => continue };
        for ent in rd.flatten() {
            let ver = ent.file_name().to_string_lossy().to_string();
            if !looks_like_version(&ver) { continue; }
            let cand = ent.path().join(subdir);
            if cand.is_dir() && !found.iter().any(|(p, _)| p == &cand) {
                found.push((cand, ver));
            }
        }
    }
    found.sort_by(|a, b| version_key(&a.1).cmp(&version_key(&b.1)));
    found
}

fn find_qt(supported: &[String]) -> PathBuf {
    let allow_untested = std::env::var("RUST_QT_ALLOW_UNTESTED")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false);
    let support_list = if supported.is_empty() { "(empty)".to_string() } else { supported.join(", ") };

    for var in ["RUST_QT_DIR", "WEBTOOL_QT_DIR", "QTDIR"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                let p = PathBuf::from(&v);
                if !p.is_dir() {
                    panic!(
                        "{var} is set to '{}', but that directory does not exist.\nPoint it at the Qt 6 installation root (the directory that contains lib/ and include/).\nSupported Qt versions: {support_list}",
                        p.display()
                    );
                }
                let version = qt_version(&p).unwrap_or_else(|| "unknown".to_string());
                let is_supported = supported.iter().any(|s| s == &version);
                if !is_supported {
                    if !allow_untested {
                        panic!(
                            "Qt at '{}' ({var}) reports version {version}, which is not in the verified list ({support_list}).\nThis Qt version has NOT been tested with Rust-Qt and may have unknown bugs.\nIf you still want to force compiling against it, set RUST_QT_ALLOW_UNTESTED=1 and run again.\n(Or add the version to your support list via RUST_QT_SUPPORT_FILE.)",
                            p.display()
                        );
                    }
                    println!("cargo:warning=Using UNTESTED Qt {version} at {} — not in the verified list ({support_list}); unknown bugs are possible.", p.display());
                }
                return p;
            }
        }
    }

    let installed = scan_qt_installations();
    if installed.is_empty() {
        let os = target_os();
        let example = if os == "windows" { "D:/Qt/6.11.2/msvc2022_64" } else { "~/Qt/6.11.2/macos" };
        let extra = if os == "windows" {
            "\nInstall via Qt Online Installer: Qt 6.11.2 > MSVC 2022 64-bit (not MinGW).\nBuild from an x64 MSVC developer prompt where vcvars64.bat has been run."
        } else { "" };
        panic!(
            "Qt 6 development kit not found.\nVerified Qt versions: {support_list}\nScanned standard locations but found none.\nSet RUST_QT_DIR to your Qt 6 installation root, for example: RUST_QT_DIR={example}{extra}"
        );
    }

    // Prefer the highest verified version installed.
    let best_supported = installed.iter().filter(|(_, v)| supported.iter().any(|s| s == v)).max_by_key(|(_, v)| version_key(v));
    if let Some((p, v)) = best_supported {
        println!("cargo:rustc-env=RUST_QT_VERSION={v}");
        return p.clone();
    }

    let detected = installed.iter().map(|(p, v)| format!("  - Qt {v} at {}", p.display())).collect::<Vec<_>>().join("\n");
    if !allow_untested {
        panic!(
            "Found Qt installation(s), but none is in the verified list.\nVerified Qt versions: {support_list}\nDetected:\n{detected}\nThese versions have NOT been tested with Rust-Qt and may have unknown bugs.\nTo force-compile with the newest detected version, set RUST_QT_ALLOW_UNTESTED=1 and run again.\nYou can also set RUST_QT_DIR to a specific installation, or point RUST_QT_SUPPORT_FILE at your own support list."
        );
    }
    let (p, v) = installed.last().unwrap();
    println!("cargo:warning=Using UNTESTED Qt {v} at {} — not in the verified list ({support_list}); unknown bugs are possible. Set RUST_QT_DIR to choose another installation.", p.display());
    println!("cargo:rustc-env=RUST_QT_VERSION={v}");
    p.clone()
}

fn check_qt(qt: &Path) {
    if !qt.is_dir() {
        panic!("Qt directory not found: {}", qt.display());
    }
    match target_os().as_str() {
        "windows" => {
            let lib = qt.join("lib");
            let missing: Vec<&str> = ["Qt6Core.lib", "Qt6Gui.lib", "Qt6Widgets.lib", "Qt6Svg.lib"]
                .into_iter()
                .filter(|name| !lib.join(name).is_file())
                .collect();
            if !missing.is_empty() {
                panic!(
                    "Qt directory '{}' is missing {} in lib/.\n\
                     Install the 'Qt 6.11.2 > MSVC 2022 64-bit' kit (including Qt SVG), or point RUST_QT_DIR at a complete development kit.",
                    qt.display(), missing.join(", ")
                );
            }
        }
        "macos" => {
            let lib = qt.join("lib");
            let missing: Vec<&str> = ["QtCore", "QtGui", "QtWidgets", "QtSvg"]
                .into_iter()
                .filter(|name| !lib.join(format!("{name}.framework")).is_dir())
                .map(|name| if name == "QtCore" { "QtCore.framework" } else if name == "QtGui" { "QtGui.framework" } else if name == "QtWidgets" { "QtWidgets.framework" } else { "QtSvg.framework" })
                .collect();
            if !missing.is_empty() {
                panic!(
                    "Qt directory '{}' is missing {} in lib/.\n\
                     Install the Qt 6 development kit (Core, Gui, Widgets, Svg), or point RUST_QT_DIR at a complete kit.",
                    qt.display(), missing.join(", ")
                );
            }
        }
        _ => {}
    }
}

fn shim_sources(build: &mut cc::Build) {
    build.cpp(true).std("c++17").file("cpp/qtshim.cpp");
}

fn build_macos(qt: &Path) {
    let lib = qt.join("lib");
    let mut build = cc::Build::new();
    shim_sources(&mut build);
    build.flag("-F").flag(&lib).flag("-Wno-deprecated-declarations");
    for m in MODULES {
        build.include(lib.join(format!("{m}.framework/Headers")));
    }
    build.compile("rust_qt_shim");
    println!("cargo:rustc-link-search=native={}", lib.display());
    println!("cargo:rustc-link-search=framework={}", lib.display());
    println!("cargo:rustc-link-arg=-F{}", lib.display());
    for m in MODULES { println!("cargo:rustc-link-lib=framework={m}"); }
    println!("cargo:rustc-link-lib=objc");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib.display());
}

fn build_windows(qt: &Path) {
    let lib = qt.join("lib");
    let include = qt.join("include");
    let mut build = cc::Build::new();
    shim_sources(&mut build);
    build.flag("/Zc:__cplusplus");
    build.flag("/permissive-");
    build.define("NOMINMAX", None);
    build.include(&include);
    for m in MODULES { build.include(include.join(m)); }
    build.compile("rust_qt_shim");
    println!("cargo:rustc-link-search=native={}", lib.display());
    for m in ["Qt6Core", "Qt6Gui", "Qt6Widgets", "Qt6Svg"] { println!("cargo:rustc-link-lib={m}"); }
    // Common Win32 libraries Qt's import libraries reference.
    for libname in [
        "user32", "gdi32", "shell32", "ole32", "oleaut32", "uuid", "advapi32",
        "winmm", "ws2_32", "imm32", "dwmapi", "uxtheme", "comdlg32",
    ] {
        println!("cargo:rustc-link-lib={libname}");
    }
}

fn build_linux(qt: &Path) {
    let lib = qt.join("lib");
    let include = qt.join("include");
    let mut build = cc::Build::new();
    shim_sources(&mut build);
    build.include(&include);
    for m in MODULES { build.include(include.join(m)); }
    build.flag("-Wno-deprecated-declarations");
    build.compile("rust_qt_shim");
    println!("cargo:rustc-link-search=native={}", lib.display());
    for m in ["Qt6Core", "Qt6Gui", "Qt6Widgets", "Qt6Svg"] { println!("cargo:rustc-link-lib={m}"); }
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib.display());
}

fn main() {
    println!("cargo:rerun-if-changed=cpp/qtshim.cpp");
    println!("cargo:rerun-if-env-changed=RUST_QT_DIR");
    println!("cargo:rerun-if-env-changed=WEBTOOL_QT_DIR");
    println!("cargo:rerun-if-env-changed=QTDIR");
    println!("cargo:rerun-if-env-changed=RUST_QT_SUPPORT_FILE");
    println!("cargo:rerun-if-env-changed=RUST_QT_ALLOW_UNTESTED");
    let support_path = std::env::var("RUST_QT_SUPPORT_FILE").ok().filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("qt-support.txt"));
    println!("cargo:rerun-if-changed={}", support_path.display());
    let supported = read_support_file(&support_path);
    let qt = find_qt(&supported);
    check_qt(&qt);
    match target_os().as_str() {
        "macos" => build_macos(&qt),
        "windows" => build_windows(&qt),
        _ => build_linux(&qt),
    }
    println!("cargo:rustc-env=RUST_QT_DIR={}", qt.display());
}
