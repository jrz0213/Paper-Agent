use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/yanji.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let is_msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let output = dir.join(if is_msvc { "yanji.res" } else { "yanji.o" });
    let status = if is_msvc {
        Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&output)
            .arg("app.rc")
            .status()
    } else {
        // app.rc is self-contained. On native Windows use type to pass the UTF-8 text through.
        let mut windres = Command::new(env::var_os("WINDRES").unwrap_or_else(|| "windres".into()));
        if cfg!(windows) {
            windres.args([
                "--preprocessor=cmd.exe",
                "--preprocessor-arg=/d",
                "--preprocessor-arg=/c",
                "--preprocessor-arg=type",
            ]);
        }
        windres
            .args(["--codepage=65001", "-i", "app.rc", "-O", "coff", "-o"])
            .arg(&output)
            .status()
    }
    .expect("Windows resource compiler required (rc.exe or windres)");
    assert!(status.success(), "Windows resource compilation failed");
    println!("cargo:rustc-link-arg={}", output.display());
}
