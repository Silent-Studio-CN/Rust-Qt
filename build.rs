use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=cpp/qtshim.cpp");
    println!("cargo:rerun-if-env-changed=WEBTOOL_QT_DIR");
    let qt = std::env::var("WEBTOOL_QT_DIR").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_default();
        format!("{home}/Qt/6.11.2/macos")
    });
    let lib = PathBuf::from(&qt).join("lib");
    let mut build = cc::Build::new();
    build.cpp(true)
        .std("c++17")
        .file("cpp/qtshim.cpp")
        .flag("-F").flag(&lib)
        .flag("-Wno-deprecated-declarations");
    for fw in ["QtCore", "QtGui", "QtWidgets", "QtSvg"] {
        build.include(lib.join(format!("{fw}.framework/Headers")));
    }
    build.compile("webtool_qt_shim");
    println!("cargo:rustc-link-search=native={}", lib.display());
    println!("cargo:rustc-link-search=framework={}", lib.display());
    println!("cargo:rustc-link-arg=-F{}", lib.display());
    for fw in ["QtCore", "QtGui", "QtWidgets", "QtSvg"] {
        println!("cargo:rustc-link-lib=framework={fw}");
    }
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib.display());
    println!("cargo:rustc-env=WEBTOOL_QT_DIR={qt}");
}
