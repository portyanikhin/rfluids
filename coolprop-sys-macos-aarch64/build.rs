use std::{
    env, fs,
    path::{Path, PathBuf},
};

const LIB_FILE_NAME: &str = "libCoolProp.dylib";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=lib/{LIB_FILE_NAME}");
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap().to_lowercase();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap().to_lowercase();
    if target_os == "macos" && target_arch == "aarch64" {
        let src_path = Path::new("lib").join(LIB_FILE_NAME);
        let target_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join(LIB_FILE_NAME);
        fs::copy(&src_path, &target_path).expect("CoolProp library should be copied to `OUT_DIR`");
    }
}
