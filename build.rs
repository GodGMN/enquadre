// Embeds the app icon (assets/logo/enquadre.ico) in Enquadre.exe on Windows hosts, so Explorer,
// the taskbar and Alt+Tab show the Crop mark. Linux preview builds skip it.
fn main() {
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for name in ["Inter-Regular.ttf", "Inter-Medium.ttf", "Inter-SemiBold.ttf", "JetBrainsMono-Medium.ttf"] {
        let path = format!("assets/fonts/{name}");
        println!("cargo:rerun-if-changed={path}");
        let bytes = std::fs::read(path).expect("read bundled font");
        let compressed = miniz_oxide::deflate::compress_to_vec(&bytes, 9);
        std::fs::write(output.join(name), compressed).expect("write compressed font");
    }

    println!("cargo:rerun-if-changed=assets/logo/enquadre.ico");
    println!("cargo:rerun-if-changed=assets/logo/tray.ico");
    println!("cargo:rerun-if-changed=assets/enquadre.manifest");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_manifest_file("assets/enquadre.manifest");
        resource.set_icon("assets/logo/enquadre.ico");
        resource.set_icon_with_id("assets/logo/tray.ico", "2");
        // File properties: the version comes from Cargo.toml; these name it as the app.
        resource.set("ProductName", "Enquadre");
        resource.set("FileDescription", "Enquadre");
        resource.set("LegalCopyright", "Copyright (c) 2026 Microck");
        resource.compile().expect("compile Windows resources");
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            // Only editor processes need the graphics and text stacks. The tray loads WinHTTP
            // on its first network request. Let the Windows loader resolve these on first use.
            println!("cargo:rustc-link-lib=delayimp");
            for dll in ["d3d11", "dcomp", "dwrite", "dxgi", "icuuc", "winhttp"] {
                println!("cargo:rustc-link-arg=/DELAYLOAD:{dll}.dll");
            }
        }
    }
}
