//! Mesure reproductible sur des images synthétiques, sans accès au bureau.
//! cargo run --release -p ccraft-coeur --example mesurer_defilement
use ccraft_coeur::{
    ImageRvba,
    defilement::{BUDGET, Bandes, Planche},
};
use std::time::Instant;

fn bande(horizontal: bool, offset: u32) -> ImageRvba {
    let (l, h) = if horizontal { (1024, 320) } else { (320, 1024) };
    let mut pixels = Vec::with_capacity((l * h * 4) as usize);
    for y in 0..h {
        for x in 0..l {
            let (a, b) = if horizontal {
                (x + offset, y)
            } else {
                (y + offset, x)
            };
            pixels.extend_from_slice(&[a as u8, (a >> 8) as u8, b as u8, 255]);
        }
    }
    ImageRvba::new(l, h, pixels).unwrap()
}
fn main() {
    for axe in [false, true] {
        let mut p = Planche::commencer(&bande(axe, 0), Bandes::default(), BUDGET).unwrap();
        let mut durees = vec![];
        for i in 1..=64 {
            let image = bande(axe, 512 * i);
            let debut = Instant::now();
            p.ajouter(&image).unwrap();
            durees.push(debut.elapsed());
        }
        let debut = Instant::now();
        let _ = p.apercu(480, true);
        let apercu = debut.elapsed();
        durees.sort();
        println!(
            "{:?} · {} octets de tuiles · médiane {:?} · p95 {:?} · aperçu {:?}",
            p.dimensions(true),
            p.octets(),
            durees[32],
            durees[60],
            apercu
        );
        assert!(p.complete() && p.octets() <= BUDGET)
    }
}
