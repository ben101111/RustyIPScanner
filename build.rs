use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let (path, mut cmd) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let path = dir.join("rustyipscanner.res");
        let mut cmd = Command::new("rc.exe");
        cmd.arg("/nologo")
            .arg("/fo")
            .arg(&path)
            .arg("rustyipscanner.rc");
        println!("cargo:rustc-link-arg=/MANIFEST:NO");
        (path, cmd)
    } else {
        let path = dir.join("rustyipscanner.o");
        let mut cmd = Command::new(
            env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into()),
        );
        cmd.args(["-i", "rustyipscanner.rc", "-O", "coff", "-o"])
            .arg(&path);
        println!("cargo:rustc-link-arg=-Wl,--no-insert-timestamp");
        (path, cmd)
    };
    let status = cmd
        .current_dir("assets")
        .status()
        .expect("Windows resource compiler required (Windows SDK or MinGW)");
    assert!(status.success(), "resource compilation failed");
    println!("cargo:rustc-link-arg={}", path.display());
}
