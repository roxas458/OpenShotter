fn main() {
    println!("cargo:rerun-if-changed=assets/openshotter.ico");
    #[cfg(target_os = "windows")]
    {
        if std::path::Path::new("assets/openshotter.ico").exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/openshotter.ico");
            res.set("FileDescription", "OpenShotter screenshot utility");
            res.set("ProductName", "OpenShotter");
            res.set("OriginalFilename", "openshotter.exe");
            res.compile().expect("failed to embed Windows application icon");
        }
    }
}
