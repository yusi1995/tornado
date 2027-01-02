fn main() {
    println!("cargo:rerun-if-changed=tornado.rc");
    println!("cargo:rerun-if-changed=ui");
    embed_resource::compile("tornado.rc", embed_resource::NONE).manifest_optional().unwrap();
}
