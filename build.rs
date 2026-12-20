use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The portable Windows build runs this script on Linux.
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }

    println!("cargo:rerun-if-changed=assets/acalc.rc");
    println!("cargo:rerun-if-changed=assets/acalc.ico");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let script = out.join("acalc.rc");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
    );
    let template = std::fs::read_to_string("assets/acalc.rc").unwrap();
    std::fs::write(
        &script,
        template
            .replace("@NUMBERS@", &numbers)
            .replace("@VERSION@", version),
    )
    .unwrap();
    let target = env::var("TARGET").unwrap();
    let (mut compiler, resource) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let mut rc =
            find_msvc_tools::find(&target, "rc.exe").unwrap_or_else(|| Command::new("rc.exe"));
        let resource = out.join("acalc.res");
        rc.args(["/nologo", "/fo"]).arg(&resource).arg(&script);
        (rc, resource)
    } else {
        println!("cargo:rerun-if-env-changed=WINDRES");
        let tool = env::var_os("WINDRES").unwrap_or_else(|| {
            if cfg!(windows) {
                "windres".into()
            } else {
                let arch = target.split('-').next().unwrap();
                format!("{arch}-w64-mingw32-windres").into()
            }
        });
        let mut windres = Command::new(tool);
        let resource = out.join("acalc.o");
        windres
            .args(["-O", "coff", "-i"])
            .arg(&script)
            .arg("-o")
            .arg(&resource);
        (windres, resource)
    };

    compiler.current_dir("assets");
    let status = compiler
        .status()
        .unwrap_or_else(|err| panic!("cannot run {compiler:?}: {err}"));
    assert!(status.success(), "{compiler:?} failed with {status}");
    println!("cargo:rustc-link-arg-bin=acalc={}", resource.display());
}
