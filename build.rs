use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/vertice.ico");
    println!("cargo:rerun-if-changed=assets/vertice.rc");
    println!("cargo:rerun-if-changed=assets/vertice.manifest");
    println!("cargo:rerun-if-env-changed=VERTICE_LLVM");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let windres = PathBuf::from(env::var_os("VERTICE_LLVM").unwrap_or_default())
        .join(format!("{arch}-w64-mingw32-windres.exe"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("vertice.res.o");
    let result = Command::new(windres)
        .current_dir("assets")
        .args(["--codepage=65001", "-i", "vertice.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("Se necesita windres de LLVM-MinGW");
    assert!(result.success(), "windres");
    println!("cargo:rustc-link-arg={}", out.display());
}
