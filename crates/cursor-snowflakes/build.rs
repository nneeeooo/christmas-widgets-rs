fn main() {
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rerun-if-changed=../../assets/snowflakes/app.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/snowflakes/app.ico");
        res.compile().expect("embed snowflakes icon");
    }
}
