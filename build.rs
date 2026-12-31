//! Gives the Windows executable its icon.

fn main() {
    println!("cargo:rerun-if-changed=assets/launcher/yuragi.ico");
    #[cfg(windows)]
    if let Err(error) =
        winresource::WindowsResource::new().set_icon("assets/launcher/yuragi.ico").compile()
    {
        println!("cargo:warning=the executable has no icon: {error}");
    }
}
