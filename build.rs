use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target = env::var("TARGET").expect("TARGET is always set by Cargo");
    if target != "x86_64-unknown-linux-gnu" {
        return;
    }

    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let asm_dir = manifest_dir.join("asm");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("vectopop-asm");
    fs::create_dir_all(&out_dir).expect("create asm output directory");

    for file in [
        "countsse2_64.S",
        "countavx2_64.S",
        "countavx512_64.S",
        "kernelsse2.S",
        "kernelavx2.S",
        "kernelavx512.S",
    ] {
        println!("cargo:rerun-if-changed={}", asm_dir.join(file).display());
    }

    let cc = env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let ar = env::var("AR").unwrap_or_else(|_| "ar".to_string());

    let objects = [
        ("countsse2_64.S", &[][..]),
        ("countavx2_64.S", &["-mavx2", "-mbmi2"][..]),
        (
            "countavx512_64.S",
            &["-mavx512f", "-mavx512bw", "-mbmi2"][..],
        ),
    ]
    .into_iter()
    .map(|(file, flags)| assemble(&cc, &asm_dir, &out_dir, file, flags))
    .collect::<Vec<_>>();

    let archive = out_dir.join("libvectopop_asm.a");
    let status = Command::new(&ar)
        .arg("crus")
        .arg(&archive)
        .args(&objects)
        .status()
        .expect("failed to start ar");
    assert!(
        status.success(),
        "archiver failed for {}",
        archive.display()
    );

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=vectopop_asm");
}

fn assemble(cc: &str, asm_dir: &PathBuf, out_dir: &PathBuf, file: &str, flags: &[&str]) -> PathBuf {
    let src = asm_dir.join(file);
    let obj = out_dir.join(file.replace(".S", ".o"));

    let status = Command::new(cc)
        .arg("-c")
        .arg("-fPIC")
        .arg("-x")
        .arg("assembler-with-cpp")
        .arg("-I")
        .arg(asm_dir)
        .args(flags)
        .arg(&src)
        .arg("-o")
        .arg(&obj)
        .status()
        .expect("failed to start assembler");

    assert!(status.success(), "assembler failed for {}", src.display());
    obj
}
