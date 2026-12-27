use std::path::{Path, PathBuf};

const DEFAULT_QT_VERSION: &str = "6.11.2";
const MODULES: [&str; 4] = ["QtCore", "QtGui", "QtWidgets", "QtSvg"];

fn target_os() -> String {
    std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default()
}

fn default_qt_dir() -> Option<PathBuf> {
    match target_os().as_str() {
        "macos" => {
            let home = std::env::var("HOME").ok()?;
            Some(PathBuf::from(home).join(format!(".local/Qt/{DEFAULT_QT_VERSION}/macos")))
        }
        _ => None,
    }
}

fn qt_dir() -> PathBuf {
    for var in ["RUST_QT_DIR", "WEBTOOL_QT_DIR"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() { return PathBuf::from(v); }
        }
    }
    if target_os() == "macos" {
        if let Ok(home) = std::env::var("HOME") {
            for p in [
                PathBuf::from(&home).join(format!("Qt/{DEFAULT_QT_VERSION}/macos")),
                PathBuf::from(&home).join(format!(".local/Qt/{DEFAULT_QT_VERSION}/macos")),
            ] {
                if p.is_dir() { return p; }
            }
        }
    }
    if target_os() == "windows" {
        for p in [
            format!("D:/Qt/{DEFAULT_QT_VERSION}/msvc2022_64"),
            format!("C:/Qt/{DEFAULT_QT_VERSION}/msvc2022_64"),
        ] {
            if Path::new(&p).is_dir() { return PathBuf::from(p); }
        }
    }
    default_qt_dir().unwrap_or_else(|| PathBuf::from(format!("Qt/{DEFAULT_QT_VERSION}/macos")))
}

fn check_qt(qt: &Path) {
    if !qt.is_dir() {
        panic!(
            "Qt directory not found: {}. Set RUST_QT_DIR to your Qt 6 installation root              (macOS: ~/Qt/6.11.2/macos, Windows: D:\\Qt\\6.11.2\\msvc2022_64)",
            qt.display()
        );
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
    let qt = qt_dir();
    check_qt(&qt);
    match target_os().as_str() {
        "macos" => build_macos(&qt),
        "windows" => build_windows(&qt),
        _ => build_linux(&qt),
    }
    println!("cargo:rustc-env=RUST_QT_DIR={}", qt.display());
}
