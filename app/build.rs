// Incorpora o ícone e as informações de versão no executável (Windows).
fn main() {
    println!("cargo:rerun-if-changed=pluma.rc");
    println!("cargo:rerun-if-changed=assets/pluma.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("pluma.rc", embed_resource::NONE).manifest_optional().unwrap();
    }
}