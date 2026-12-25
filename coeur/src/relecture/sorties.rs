use super::*;
use serde_json::json;
use std::fmt::Write;

fn echapper(s: &str) -> String {
    taire(&crate::mode_operatoire::echapper(
        &s.split_whitespace().collect::<Vec<_>>().join(" "),
        true,
    ))
}
/// Un avis vient d'un tiers : collé dans une issue, « @all » y préviendrait tout le projet.
/// Une espace sans largeur coupe la mention, une barre oblique ne suffirait pas : GitLab et
/// GitHub cherchent les mentions une fois le Markdown lu. Une adresse électronique reste entière.
fn taire(s: &str) -> String {
    let mut sortie = String::with_capacity(s.len());
    let mut avant = ' ';
    for c in s.chars() {
        sortie.push(c);
        if c == '@' && !(avant.is_ascii_alphanumeric() || avant == '_') {
            sortie.push_str("&#8203;");
        }
        avant = c;
    }
    sortie
}
pub type Fichiers = Vec<(String, Vec<u8>)>;
impl Dossier {
    fn autoriser(&self, visa: &str) -> Bilan<()> {
        exiger(self.visa()? == visa, Refus::Accord)
    }
    /// Liste blanche, sans historique privé, images précédentes ni chemins.
    pub fn lecteur(&self, visa: &str, discussions: bool, anglais: bool) -> Bilan<String> {
        self.autoriser(visa)?;
        let vues: Vec<_> = self
            .vues
            .iter()
            .map(|v| json!({"nom":v.nom,"legende":v.legende,"png":v.actuelle().png}))
            .collect();
        let mut fils = vec![];
        if discussions {
            for f in &self.fils {
                let v = &self.vues[f.initial.vue];
                if !f.ouvert() || !f.pret(v) {
                    continue;
                }
                let mut m = f.initial.clone();
                m.zone = f.cible().1;
                let question = f
                    .historique
                    .last()
                    .filter(|d| d.choix == Choix::Preciser)
                    .map(|d| &d.motif);
                fils.push(json!({"initial":m,"reponses":f.reponses,"question":question}));
            }
        }
        let public = json!({"titre":self.titre,"revision":self.revision(),"vues":vues,"fils":fils,"anglais":anglais});
        Ok(include_str!("lecteur.html").replacen(
            "{{DOSSIER}}",
            &public.to_string().replace('<', "\\u003c"),
            1,
        ))
    }
    pub fn rapport(&self, visa: &str, en: bool) -> Bilan<Fichiers> {
        self.autoriser(visa)?;
        let l = |fr: &'static str, us: &'static str| if en { us } else { fr };
        let mut fichiers = vec![];
        let mut md = format!(
            "# {}\n\n{} · {} / {}\n\n",
            echapper(&self.titre),
            l("Points ouverts", "Open comments"),
            self.fils.iter().filter(|f| f.ouvert()).count(),
            self.fils.len()
        );
        for (i, v) in self.vues.iter().enumerate() {
            writeln!(
                &mut md,
                "## {}. {}\n\n{}\n",
                i + 1,
                echapper(&v.nom),
                echapper(&v.legende)
            )
            .unwrap();
            // La preuve courante seule. L'état d'origine peut avoir été remasqué ensuite.
            let fichier = format!("vue-{:03}.png", i + 1);
            writeln!(
                &mut md,
                "![{} {} · V{}]({fichier})\n",
                l("Vue", "View"),
                i + 1,
                v.images.len()
            )
            .unwrap();
            fichiers.push((
                fichier,
                base64::decoder(&v.actuelle().png).map_err(|_| Refus::Format)?,
            ));
            for (n, f) in self
                .fils
                .iter()
                .enumerate()
                .filter(|(_, f)| f.initial.vue == i)
            {
                let genre = match f.initial.nature {
                    Nature::Suggestion => "Suggestion",
                    Nature::Question => "Question",
                    Nature::Probleme => l("Problème", "Issue"),
                    Nature::Blocage => l("Blocage", "Blocker"),
                };
                writeln!(
                    &mut md,
                    "### {}. {genre} · {} · V{}\n",
                    n + 1,
                    if f.ouvert() {
                        l("Ouvert", "Open")
                    } else {
                        l("Clos", "Closed")
                    },
                    f.version
                )
                .unwrap();
                if let Some([x, y, w, h]) = f.initial.zone {
                    writeln!(&mut md, "- V{} · ({x}, {y}) · {w} × {h} px", f.version).unwrap()
                }
                for m in f.messages() {
                    writeln!(
                        &mut md,
                        "- **{}** — {}",
                        echapper(&m.auteur),
                        echapper(&m.texte)
                    )
                    .unwrap()
                }
                for d in &f.historique {
                    let action = match d.choix {
                        Choix::Accepter => l("Accepté", "Accepted"),
                        Choix::Refuser => l("Refusé", "Declined"),
                        Choix::Reporter => l("Reporté", "Deferred"),
                        Choix::Preciser => l("Précision demandée", "Clarification requested"),
                        Choix::Rouvrir => l("Rouvert", "Reopened"),
                        Choix::Rattacher => l("Rattaché", "Linked"),
                        Choix::Valider => l("Correction validée", "Correction verified"),
                        Choix::Revoir => l("À revoir", "Check again"),
                    };
                    write!(&mut md, "- V{} · {action}", d.version).unwrap();
                    if let Some([x, y, w, h]) = d.zone {
                        write!(&mut md, " · ({x}, {y}) · {w} × {h} px").unwrap()
                    }
                    if !d.motif.is_empty() {
                        write!(&mut md, " — {}", echapper(&d.motif)).unwrap()
                    }
                    md.push('\n')
                }
                md.push('\n')
            }
        }
        fichiers.push(("README.md".into(), md.into_bytes()));
        Ok(fichiers)
    }
}
