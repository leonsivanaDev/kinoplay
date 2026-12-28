fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/app_icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app_icon.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource skipped: {e}");
        }
    }
}
