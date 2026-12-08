fn main() {
    println!("cargo:rerun-if-changed=../../assets/snowflakes/app.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/snowflakes/app.ico");
    res.compile().expect("embed snowflakes icon");
}
