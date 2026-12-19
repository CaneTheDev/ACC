use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=VERSION");
    println!("cargo:rerun-if-changed=src/ui");
    println!("cargo:rerun-if-changed=assets/app.ico");

    let version = fs::read_to_string("VERSION")
        .map(|v| v.trim().to_string())
        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string());
    println!("cargo:rustc-env=APP_VERSION={version}");

    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into());
    slint_build::compile_with_config("src/ui/app.slint", config)
        .expect("Failed to compile Slint UI");

    #[cfg(target_os = "windows")]
    {
        if Path::new("assets/app.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/app.ico");
            res.set("ProductName", "Account Timer");
            res.set("FileDescription", "Account Timer (Rust + Slint)");
            res.set("FileVersion", &version);
            res.set("ProductVersion", &version);
            if let Err(err) = res.compile() {
                println!("cargo:warning=Could not embed Windows icon: {err}");
            }
        }
    }
}
