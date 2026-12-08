fn main() {
    println!("cargo:rerun-if-changed=../../assets/tree/app.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/tree/app.ico");
    res.compile().expect("embed tree icon");
}
