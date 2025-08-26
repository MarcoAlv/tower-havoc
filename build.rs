fn main() {
    if let Ok(libpath) = std::env::var("SDL2_LIB_PATH") {
        println!("cargo:rustc-link-search={}", libpath);
    }
}
