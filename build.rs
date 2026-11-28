// Embeds the app icon (assets/logo/enquadre.ico) in Enquadre.exe on Windows hosts, so Explorer,
// the taskbar and Alt+Tab show the Crop mark. Linux preview builds skip it.
fn main() {
    println!("cargo:rerun-if-changed=assets/logo/enquadre.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/logo/enquadre.ico");
        // File properties: the version comes from Cargo.toml; these name it as the app.
        resource.set("ProductName", "Enquadre");
        resource.set("FileDescription", "Enquadre");
        resource.set("LegalCopyright", "Copyright (c) 2026 Microck");
        resource.compile().expect("compile Windows resources");
    }
}
