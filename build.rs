fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.set("ProductName", "CJX desktop");
        res.set("FileDescription", "CJX desktop - 免费桌面美化工具");
        res.set("CompanyName", "CJX Studio");
        res.set("LegalCopyright", "Copyright (C) 2026 CJX Studio");
        res.set("ProductVersion", "1.2.0.0");
        res.set("FileVersion", "1.2.0.0");
        res.set("OriginalFilename", "cjx-desktop.exe");
        res.set("InternalName", "CJX desktop");
        let _ = res.compile();
    }
    println!("cargo:rerun-if-changed=assets/app.ico");
}
