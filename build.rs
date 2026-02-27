use std::env;
use std::fs;
use std::path::Path;

/// Links required NI-Vision libraries and copies LogPolarE.apd to target dir.
fn main() {
    // Copy LogPolarE.apd to target directory
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let profile = env::var("PROFILE").unwrap();
    
    let src_file = Path::new(&manifest_dir).join("LogPolarE.apd");
    let target_dir = Path::new(&manifest_dir)
        .join("target")
        .join(&profile);  //  Borrow with &
    
    if src_file.exists() {
        fs::create_dir_all(&target_dir).ok();
        let dst_file = target_dir.join("LogPolarE.apd");
        if let Err(e) = fs::copy(&src_file, &dst_file) {
            println!("cargo:warning=Failed to copy LogPolarE.apd: {}", e);
        } else {
            println!("cargo:info=LogPolarE.apd copied to target/{}", profile);
        }
    }
    
    println!("cargo:rerun-if-changed=LogPolarE.apd");
    // Link NI-Vision library
	println!("cargo:rustc-link-lib=lib\\nivision");
}
