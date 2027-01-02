fn main() {
    println!("cargo:rerun-if-env-changed=RLIGHT_REPO");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "RLight");
        res.set("FileDescription", "RLight");
        res.set("CompanyName", "LM");
        res.set("LegalCopyright", "LM");
        res.set("OriginalFilename", "RLight.exe");
        res.compile().expect("не вдалося вбудувати ресурси");
    }
}
