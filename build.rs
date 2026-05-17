// build.rs - Windows linkage for zmq-sys
fn main() {
    #[cfg(target_os = "windows")]
    println!("cargo:rustc-link-lib=advapi32");
}
