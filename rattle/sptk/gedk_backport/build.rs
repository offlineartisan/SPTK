use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_RATTLE");
    if env::var_os("CARGO_FEATURE_RATTLE").is_none() {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir
        .join("../../..")
        .canonicalize()
        .expect("resolve repo root");
    let proto_dir = repo_root.join("prototypes");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    for rel in [
        "sptk/BUILD.bazel",
        "sptk/src/lib.rt",
        "sptk/specs/Lib.antt",
        "sptk/proofs/Lib.antt",
        "sptk/base/BUILD.bazel",
        "sptk/base/src/lib.rt",
        "sptk/base/specs/Lib.antt",
        "sptk/base/proofs/Invariants.antt",
        "sptk/base/proofs/Lib.antt",
        "sptk/opt/BUILD.bazel",
        "sptk/opt/src/lib.rt",
        "sptk/opt/specs/Lib.antt",
        "sptk/opt/proofs/Invariants.antt",
        "sptk/opt/proofs/Lib.antt",
    ] {
        println!("cargo:rerun-if-changed={}", proto_dir.join(rel).display());
    }

    let status = Command::new("bazel")
        .current_dir(&proto_dir)
        .args([
            "build",
            "//sptk:sptk_bridge",
            "//sptk/base:sptk_base",
            "//sptk/opt:sptk_opt",
            "//sptk:libsptk_rattle.so",
        ])
        .status()
        .expect("invoke bazel build //sptk:libsptk_rattle.so");
    assert!(
        status.success(),
        "bazel build //sptk:libsptk_rattle.so failed"
    );

    let built_so = proto_dir.join("bazel-bin/sptk/libsptk_rattle.so");
    let staged_so = out_dir.join("libsptk_rattle.so");
    let _ = fs::remove_file(&staged_so);
    fs::copy(&built_so, &staged_so).expect("copy libsptk_rattle.so");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=dylib=sptk_rattle");
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", out_dir.display());
}
