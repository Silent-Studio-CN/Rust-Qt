use std::path::{Path, PathBuf};

const DEFAULT_QT_VERSION: &str = "6.11.2";
const MODULES: [&str; 4] = ["QtCore", "QtGui", "QtWidgets", "QtSvg"];

fn target_os() -> String {
    std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default()
}

fn default_candidates() -> Vec<PathBuf> {
    let ver = DEFAULT_QT_VERSION;
    match target_os().as_str() {
        "macos" => {
            let mut v = Vec::new();
            if let Ok(home) = std::env::var("HOME") {
                v.push(PathBuf::from(&home).join(format!("Qt/{ver}/macos")));
                v.push(PathBuf::from(&home).join(format!(".local/Qt/{ver}/macos")));
            }
            v
        }
        "windows" => {
            let mut v = vec![
                PathBuf::from(format!("D:/Qt/{ver}/msvc2022_64")),
                PathBuf::from(format!("C:/Qt/{ver}/msvc2022_64")),
            ];
            for key in ["USERPROFILE", "HOME"] {
                if let Ok(home) = std::env::var(key) {
                    let p = Path::new(&home).join("Qt").join(ver).join("msvc2022_64");
                    if !v.contains(&p) { v.push(p); }
                }
            }
            v
        }
        _ => Vec::new(),
    }
}

fn find_qt() -> PathBuf {
    for var in ["RUST_QT_DIR", "WEBTOOL_QT_DIR", "QTDIR"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                let p = PathBuf::from(&v);
                if p.is_dir() { return p; }
                panic!(
                    "{var} is set to '{}', but that directory does not exist.\n\
                     Point it at the Qt 6 installation root (the directory that contains lib/ and include/),\n\
                     for example: macOS ~/Qt/{ver}/macos or Windows D:/Qt/{ver}/msvc2022_64",
                    p.display(), ver = DEFAULT_QT_VERSION
                );
            }
        }
    }
    let candidates = default_candidates();
    for p in &candidates {
        if p.is_dir() { return p.clone(); }
    }
    let checked = candidates.iter().map(|p| format!("  - {}", p.display())).collect::<Vec<_>>().join("\n");
    let os = target_os();
    let example = if os == "windows" {
        format!("D:/Qt/{ver}/msvc2022_64", ver = DEFAULT_QT_VERSION)
    } else {
        format!("~/Qt/{ver}/macos", ver = DEFAULT_QT_VERSION)
    };
    let extra = if os == "windows" {
        "\n  Install via Qt Online Installer: Qt 6.11.2 > MSVC 2022 64-bit (not MinGW).\n\
         Build from an x64 MSVC developer prompt where vcvars64.bat has been run.\n\
         Other Qt 6 versions are allowed: point RUST_QT_DIR at them explicitly."
    } else {
        "\n  Other Qt 6 versions are allowed: point RUST_QT_DIR at them explicitly."
    };
    panic!(
        "Qt 6 development kit not found.\n\
         Set RUST_QT_DIR to your Qt 6 installation root.\n\
         Checked default locations:\n{checked}\n\
         Example: RUST_QT_DIR={example}{extra}"
    );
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
    let qt = find_qt();
    check_qt(&qt);
    match target_os().as_str() {
        "macos" => build_macos(&qt),
        "windows" => build_windows(&qt),
        _ => build_linux(&qt),
    }
    println!("cargo:rustc-env=RUST_QT_DIR={}", qt.display());
}
