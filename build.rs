use std::path::Path;
use std::process::Command;
use std::{env, fs};

fn main() {
    let is_arch_64 = env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap() == "64";
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let has_demo = env::var("CARGO_FEATURE_DEMO").is_ok();

    detect_likely_unlikely();

    let mut bridges = vec![
        "src/recast/recast.rs",
        "src/detour/base.rs",
        "src/detour/builder.rs",
        "src/detour/mesh.rs",
        "src/detour/query.rs",
        "src/detour_crowd/local_boundary.rs",
        "src/detour_crowd/path_corridor.rs",
        "src/detour_crowd/obstacle_avoidance.rs",
        "src/detour_crowd/crowd.rs",
    ];
    if has_demo {
        bridges.push("src/demo/demo.rs");
    }

    let mut build = cxx_build::bridges(bridges);
    build
        .flag_if_supported("-std=c++14")
        .flag_if_supported("/std:c++14")
        .flag_if_supported("/fp:precise")
        .flag_if_supported("-ffp-model=precise")
        .flag_if_supported("-ffp-contract=off");
    if target_arch == "x86" && target_env != "msvc" {
        build.flag_if_supported("-fexcess-precision=standard");
    }
    build
        .define("_CRT_SECURE_NO_WARNINGS", "1")
        .define("IS_ARCH_64", if is_arch_64 { "1" } else { "0" })
        .include("./recastnavigation/Deterministic/Include")
        .files(list_cpp_files("./recastnavigation/Deterministic/Source"))
        .include("./recastnavigation/Recast/Include")
        .files(list_cpp_files("./recastnavigation/Recast/Source"))
        .include("./recastnavigation/Detour/Include")
        .files(list_cpp_files("./recastnavigation/Detour/Source"))
        .include("./recastnavigation/DetourCrowd/Include")
        .files(list_cpp_files("./recastnavigation/DetourCrowd/Source"));
    if has_demo {
        build
            .include("./recastnavigation/RecastDemo/Include")
            .files(["./recastnavigation/RecastDemo/Source/PartitionedMesh.cpp"]);
    }
    build.compile("recastnavigation");

    println!("cargo:rerun-if-changed=src/utils.h");

    println!("cargo:rerun-if-changed=src/recast/recast.rs");
    println!("cargo:rerun-if-changed=src/recast/recast-ffi.h");

    println!("cargo:rerun-if-changed=src/detour/base.rs");
    println!("cargo:rerun-if-changed=src/detour/builder.rs");
    println!("cargo:rerun-if-changed=src/detour/mesh.rs");
    println!("cargo:rerun-if-changed=src/detour/query.rs");
    println!("cargo:rerun-if-changed=src/detour/detour-ffi.h");

    println!("cargo:rerun-if-changed=src/detour_crowd/local_boundary.rs");
    println!("cargo:rerun-if-changed=src/detour_crowd/path_corridor.rs");
    println!("cargo:rerun-if-changed=src/detour_crowd/obstacle_avoidance.rs");
    println!("cargo:rerun-if-changed=src/detour_crowd/crowd.rs");
    println!("cargo:rerun-if-changed=src/detour_crowd/crowd-ffi.h");

    println!("cargo:rerun-if-changed=src/demo/demo.rs");
    println!("cargo:rerun-if-changed=src/demo/demo-ffi.h");

    // Track the vendored deterministic fork, so that editing a C++ source or
    // header inside `recastnavigation/` rebuilds the static library. Directory
    // paths are walked recursively by cargo.
    for dir in [
        "./recastnavigation/Deterministic/Include",
        "./recastnavigation/Deterministic/Source",
        "./recastnavigation/Recast/Include",
        "./recastnavigation/Recast/Source",
        "./recastnavigation/Detour/Include",
        "./recastnavigation/Detour/Source",
        "./recastnavigation/DetourCrowd/Include",
        "./recastnavigation/DetourCrowd/Source",
        "./recastnavigation/RecastDemo/Include/PartitionedMesh.h",
        "./recastnavigation/RecastDemo/Source/PartitionedMesh.cpp",
    ] {
        println!("cargo:rerun-if-changed={dir}");
    }
}

fn detect_likely_unlikely() {
    println!("cargo:rustc-check-cfg=cfg(has_likely_unlikely)");
    println!("cargo:rerun-if-env-changed=RUSTC");
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    if let Ok(output) = Command::new(&rustc).arg("--version").output() {
        if String::from_utf8_lossy(&output.stdout).contains("nightly") {
            println!("cargo:rustc-cfg=has_likely_unlikely");
        }
    }
}

fn list_cpp_files<P: AsRef<Path>>(dir: P) -> Vec<String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_file() {
            let path = path.to_str().unwrap().to_string();
            if path.ends_with(".cpp") || path.ends_with(".cc") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}
