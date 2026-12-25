use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const CPP_SOURCES: &[&str] = &[
    "cpp/src/counter.cpp",
    "cpp/src/cpp_array_ffi.cpp",
    "cpp/src/cpp_counter_ffi.cpp",
    "cpp/src/cpp_ffi.cpp",
];

const WATCHED_HEADERS: &[&str] = &[
    "cpp/include/ffi_status.h",
    "cpp/include/point2d.h",
    "cpp/include/point2d_array.h",
    "cpp/include/str_slice.h",
    "cpp/include/cpp_array_ffi.h",
    "cpp/include/cpp_counter.h",
    "cpp/include/rust_accumulator.h",
    "cpp/include/rust_array_ffi.h",
    "cpp/include/cpp_ffi.h",
    "cpp/include/rust_ffi.h",
    "cpp/src/counter.hpp",
    "cpp/src/ffi_helpers.hpp",
    "cpp/src/rust_string_ptr.hpp",
    "cpp/src/rust_accumulator_ptr.hpp",
    "cpp/src/rust_point2d_array_guard.hpp",
];

/// Compiles a single C++ source file into an object file inside `out_dir`.
///
/// - `compiler`: C++ compiler executable (for example, `g++` or `clang++`).
/// - `source`: Relative path to the `.cpp` translation unit.
/// - `out_dir`: Cargo's `OUT_DIR` where the resulting `.o` file is written.
///
/// Example: `compile_object("g++", Path::new("cpp/src/counter.cpp"), out_dir)`
fn compile_object(compiler: &str, source: &Path, out_dir: &Path) -> PathBuf {
    let stem = source
        .file_stem()
        .expect("C++ source path must have a file stem");
    let object_path = out_dir.join(format!("{}.o", stem.to_string_lossy()));

    let status = Command::new(compiler)
        .args([
            "-std=c++17",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fPIC",
            "-O2",
            "-Icpp/include",
            "-Icpp/src",
            "-c",
        ])
        .arg(source)
        .arg("-o")
        .arg(&object_path)
        .status()
        .unwrap_or_else(|err| panic!("failed to invoke C++ compiler `{compiler}`: {err}"));

    if !status.success() {
        panic!("C++ compilation failed for {}", source.display());
    }

    object_path
}

/// Archives compiled object files into a static library named `libcpp_ffi.a`.
///
/// - `objects`: Slice of compiled `.o` file paths.
/// - `out_dir`: Cargo's `OUT_DIR` where `libcpp_ffi.a` is created.
///
/// Example: `archive_static_lib(&objects, out_dir)`
fn archive_static_lib(objects: &[PathBuf], out_dir: &Path) {
    let archive_path = out_dir.join("libcpp_ffi.a");
    let status = Command::new("ar")
        .arg("rcs")
        .arg(&archive_path)
        .args(objects)
        .status()
        .expect("failed to invoke `ar` to create libcpp_ffi.a");

    if !status.success() {
        panic!("failed to archive {}", archive_path.display());
    }
}

/// Emits Cargo rerun directives for all C++ sources and headers.
fn emit_rerun_directives() {
    for path in CPP_SOURCES.iter().chain(WATCHED_HEADERS.iter()) {
        println!("cargo:rerun-if-changed={path}");
    }
    println!("cargo:rerun-if-env-changed=CXX");
}

/// Returns the platform-appropriate C++ standard library link name.
fn cpp_stdlib_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "c++"
    } else {
        "stdc++"
    }
}

fn main() {
    emit_rerun_directives();

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR must be set by Cargo"));
    let compiler = env::var("CXX").unwrap_or_else(|_| "g++".to_string());

    let objects: Vec<PathBuf> = CPP_SOURCES
        .iter()
        .map(|src| compile_object(&compiler, Path::new(src), &out_dir))
        .collect();

    archive_static_lib(&objects, &out_dir);

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=cpp_ffi");
    println!("cargo:rustc-link-lib=dylib={}", cpp_stdlib_name());
}
