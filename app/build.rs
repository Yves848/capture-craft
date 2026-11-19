//! L'icône de l'exécutable Windows : la ressource `icone/capture-craft.res`, tirée du code
//! et versionnée (`src/icone_application.rs`), liée telle quelle. L'éditeur de liens de
//! Microsoft comme celui de zig — `cargo zigbuild`, la version testable — lisent un `.res` :
//! rien à compiler ici, et aucun outil de plus à demander.

fn main() {
    println!("cargo:rerun-if-changed=icone/capture-craft.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icone/capture-craft.res");
        println!("cargo:rustc-link-arg-bin=capture-craft={}", res.display());
    }
}
