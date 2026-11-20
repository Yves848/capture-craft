//! L'icône de l'exécutable Windows : la ressource `icone/capture-craft.res`, tirée du code
//! et versionnée (`src/icone_application.rs`), liée telle quelle. L'éditeur de liens de
//! Microsoft comme celui de zig — `cargo zigbuild`, la version testable — lisent un `.res` :
//! rien à compiler ici, et aucun outil de plus à demander.
//!
//! La marque de publication — ADR 0026 : `CAPTURE_CRAFT_PUBLICATION`, posée par les scripts
//! qui construisent une version publiée, dit que cet exécutable est la version qu'elle
//! nomme, et qu'il se met donc à jour. Une marque qui ne serait pas la version de
//! `Cargo.toml` arrête la construction : l'exécutable se croirait une autre version, et
//! prendrait ou refuserait les mises à jour à tort, sans que rien le montre.

fn main() {
    println!("cargo:rerun-if-changed=icone/capture-craft.res");
    println!("cargo:rerun-if-env-changed=CAPTURE_CRAFT_PUBLICATION");
    if let Ok(marque) = std::env::var("CAPTURE_CRAFT_PUBLICATION") {
        let version = env!("CARGO_PKG_VERSION");
        assert!(
            marque == version,
            "CAPTURE_CRAFT_PUBLICATION vaut « {marque} », la version de Cargo.toml est {version}"
        );
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icone/capture-craft.res");
        println!("cargo:rustc-link-arg-bin=capture-craft={}", res.display());
    }
}
