fn main() {
    slint_build::compile_with_config(
        "ui/app.slint",
        slint_build::CompilerConfiguration::new().with_style("fluent-dark".into()),
    )
    .unwrap();

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    // RTTL_DEV=1: сборка без запроса админа, чтобы смотреть интерфейс без UAC.
    println!("cargo:rerun-if-env-changed=RTTL_DEV");
    if std::env::var("RTTL_DEV").is_err() {
        res.set_manifest_file("assets/rttl.manifest");
    }
    res.compile().unwrap();
}
