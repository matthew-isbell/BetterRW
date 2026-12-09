fn main() {
    // Unit tests in local-tests/ are kept out of git; compile them only when the folder is here.
    println!("cargo::rustc-check-cfg=cfg(local_tests)");
    println!("cargo::rerun-if-changed=local-tests");
    if std::path::Path::new("local-tests").exists() {
        println!("cargo::rustc-cfg=local_tests");
    }
    tauri_build::build()
}
