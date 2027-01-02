//! Gives the Windows executable its icon.

fn main() {
    println!("cargo:rerun-if-changed=assets/launcher/yuragi.ico");
    #[cfg(windows)]
    if let Err(error) = winresource::WindowsResource::new()
        .set_icon("assets/launcher/yuragi.ico")
        .set("ProductName", "Yuragi")
        .set("FileDescription", "Yuragi")
        .set("LegalCopyright", "Apache-2.0")
        .compile()
    {
        println!("cargo:warning=the executable has no icon: {error}");
    }
}
