//! Requêtes en lecture seule et classement en deux temps. Les chemins
//! d'origine, expressions de recherche et notes ne sortent pas du processus.
use crate::catalogue::{self, Comptage, Fichiers, Index, Plan};
use ccraft_coeur::{Emplacement, classement::*, empreinte_sha256, est_un_mois, est_un_projet};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};
type Reponse<T> = Result<T, u8>;
fn liste(r: &Path) -> Reponse<(Vec<Fichiers>, usize)> {
    let mut incertains = 0;
    let mut fichiers = BTreeMap::new();
    let mut a_lire = vec![(r.to_owned(), false, 0)];
    while let Some((rep, prive, n)) = a_lire.pop() {
        let Ok(dossiers) = fs::read_dir(&rep) else {
            if rep == r {
                return Err(1);
            }
            incertains += 1;
            continue;
        };
        for e in dossiers {
            let Ok(e) = e else {
                incertains += 1;
                continue;
            };
            let Ok(type_f) = e.file_type() else {
                incertains += 1;
                continue;
            };
            let chemin = e.path();
            let Some(s) = chemin.file_name().and_then(|s| s.to_str()) else {
                incertains += 1;
                continue;
            };
            if type_f.is_symlink() {
                incertains += 1;
                continue;
            }
            if type_f.is_dir() {
                if n == 0 && !prive && s == ".originaux" {
                    a_lire.push((chemin, true, 0))
                } else if n <= 1 && est_un_mois(s) {
                    a_lire.push((chemin, prive, 2))
                } else if n == 0 && !s.starts_with('.') && est_un_projet(s) {
                    a_lire.push((chemin, prive, 1))
                }
                continue;
            }
            if !type_f.is_file() || n != 2 {
                continue;
            }
            let rel = chemin.strip_prefix(r).map_err(|_| 1)?;
            let parties: Vec<_> = rel.iter().filter_map(|s| s.to_str()).collect();
            let c = if prive {
                let Some(e) = Emplacement::du_document(&parties)
                    .or_else(|| Emplacement::du_texte(&parties))
                    .or_else(|| Emplacement::de_l_image_originale(&parties))
                else {
                    continue;
                };
                e.image_visible().join("/")
            } else {
                if Emplacement::de_l_image_visible(&parties).is_none() {
                    continue;
                }
                parties.join("/")
            };
            let Ok(f) = Fichiers::nouveau(r, &c) else {
                incertains += 1;
                continue;
            };
            let k = (f.projet.clone(), f.mois.clone(), f.nom.clone());
            if !prive || !fichiers.contains_key(&k) {
                fichiers.insert(k, f);
            }
        }
    }
    let mut fiches: Vec<_> = fichiers.into_values().collect();
    fiches.sort_by(|a, b| (&b.mois, &b.nom, &a.projet).cmp(&(&a.mois, &a.nom, &b.projet)));
    Ok((fiches, incertains))
}
#[derive(Default)]
struct Options {
    ids: BTreeSet<String>,
    debut: usize,
    limite: usize,
    criteres: Criteres,
    action: Option<Modification>,
    appliquer: Option<String>,
    regles: bool,
    chemins: bool,
}
fn arguments(suite: &[String], reg: &Registre, classement: bool) -> Reponse<Options> {
    let mut o = Options {
        limite: 100,
        ..Default::default()
    };
    let mut args = suite.iter();
    let mut bus = BTreeSet::new();
    while let Some(a) = args.next() {
        if a != "--id" && !bus.insert(a) {
            return Err(2);
        }
        if a == "--regles" {
            o.regles = true;
            continue;
        }
        if a == "--chemins" {
            o.chemins = true;
            continue;
        }
        let v = args.next().ok_or(2)?;
        match a.as_str() {
            "--id" => {
                if v.len() != 24
                    || !v.bytes().all(|c| c.is_ascii_hexdigit())
                    || !o.ids.insert(v.clone())
                {
                    return Err(2);
                }
            }
            "--debut" => o.debut = v.parse().map_err(|_| 2)?,
            "--limite" => o.limite = v.parse().ok().filter(|n| (1..=1000).contains(n)).ok_or(2)?,
            "--criteres" => {
                o.criteres = serde_json::from_slice(&fs::read(v).map_err(|_| 1)?).map_err(|_| 2)?
            }
            "--collection" => o.criteres = reg.collections.get(v).cloned().ok_or(1)?,
            "--texte" => o.criteres.texte = v.clone(),
            "--projet" => o.criteres.projet = Some(v.clone()),
            "--modification" => {
                o.action =
                    Some(serde_json::from_slice(&fs::read(v).map_err(|_| 1)?).map_err(|_| 2)?)
            }
            "--appliquer" => o.appliquer = Some(v.clone()),
            _ => return Err(2),
        }
    }
    if bus.contains(&"--criteres".to_string()) && bus.contains(&"--collection".to_string()) {
        return Err(2);
    }
    if classement {
        if o.ids.is_empty()
            || o.regles == o.action.is_some()
            || o.criteres != Criteres::default()
            || o.debut != 0
            || o.ids.len() > o.limite
            || o.action.as_ref() == Some(&Modification::default())
        {
            return Err(2);
        }
    } else if o.appliquer.is_some() || o.action.is_some() || o.regles {
        return Err(2);
    }
    Ok(o)
}
fn classer(
    r: &Path,
    reg: &Registre,
    fiches: &[Fichiers],
    o: &Options,
    incertains: usize,
) -> Reponse<(Value, u8)> {
    if incertains != 0 {
        return Err(1);
    }
    let mut plans = vec![];
    let mut destinations = BTreeSet::new();
    let mut resultats = vec![];
    let mut index = Index::default();
    for f in fiches {
        let id = reg.identite(&f.cle);
        if !o.ids.contains(&id) {
            continue;
        }
        let mut conflit = vec![];
        let mut preparer = || -> Option<Plan> {
            let v = index.mettre_a_jour(f, reg.regles.iter().any(|g| !g.test.couleur.is_empty()));
            if v.erreur {
                return None;
            }
            let infos = reg
                .fiches
                .get(&f.cle)
                .map(|s| s.infos.clone())
                .unwrap_or_default();
            let action = if o.regles {
                match simulation(&reg.regles, &f.nom, &f.projet, &f.mois, &v, &infos) {
                    Ok(action) => action?,
                    Err(rangs) => {
                        conflit = rangs;
                        return None;
                    }
                }
            } else {
                o.action.as_ref()?
            };
            let mut plan = catalogue::plan(r, reg, f, action, !o.regles).ok()?;
            if let Some(d) = &plan.destination
                && !destinations.insert(d.cle.clone())
            {
                plan.bloque = true
            }
            Some(plan)
        };
        let p = preparer();
        let delta=p.as_ref().map(|p|json!({"favori":p.action.favori,"ajouts":p.action.ajouter.len(),"retraits":p.action.retirer.len(),"note_modifiee":p.action.note.is_some(),"titre_modifie":p.action.titre.is_some(),"deplacement":p.destination.is_some()}));
        let mut ligne = json!({"id":id,"bloque":p.as_ref().is_none_or(|p|p.bloque),"changements":delta,"applique":false});
        if !conflit.is_empty() {
            let regles = conflit
                .iter()
                .map(|n| json!({"rang":n,"nom":reg.regles[n - 1].nom}));
            ligne["conflit"] = regles.collect();
        }
        resultats.push(ligne);
        plans.push(p);
    }
    if plans.len() != o.ids.len() {
        return Err(1);
    }
    let empreinte = empreinte_sha256(
        &serde_json::to_vec(
            &plans
                .iter()
                .map(|p| p.as_ref().map(|p| (&p.id, &p.etat, p.bloque)))
                .collect::<Vec<_>>(),
        )
        .map_err(|_| 1)?,
    );
    let mut incomplet = plans.iter().any(|p| p.as_ref().is_none_or(|p| p.bloque));
    if let Some(attendu) = &o.appliquer {
        if attendu != &empreinte || incomplet {
            return Err(1);
        }
        for (ligne, p) in resultats.iter_mut().zip(plans) {
            if catalogue::appliquer(r, &p.ok_or(1)?).is_err() {
                incomplet = true;
                break;
            }
            ligne["applique"] = json!(true);
        }
    }
    Ok((
        json!({"format":"capture-craft/bibliotheque","version":1,"complet":!incomplet,"simulation":o.appliquer.is_none(),"plan":empreinte,"resultats":resultats}),
        if incomplet { 3 } else { 0 },
    ))
}
fn ligne(id: &str, v: &Releve, reg: &Registre, f: &Fichiers) -> Value {
    let s = reg.fiches.get(&f.cle);
    let ocr = match &v.texte {
        Lecture::Lue(_) => "lu",
        Lecture::Echec => "echec",
        Lecture::Attente => "attente",
        Lecture::Indisponible => "indisponible",
        Lecture::Perimee => "perime",
    };
    json!({"id":id,"dimensions":v.dimensions,"annotations":v.types.len(),"favori":s.is_some_and(|s|s.infos.favori),"etiquettes":s.map_or(0,|s|s.infos.etiquettes.len()),"lecture":ocr,
           "utilisations_connues":s.map_or(0,|s|s.usages.len()),"a_revoir":s.is_some_and(|s|s.revoir(v)||s.usages.iter().any(|u|!u.document.is_file())),
           "pile":reg.piles.iter().find(|p|p.iter().any(|i|i==id)).map(|p|json!({"couverture":p.first(),"membres":p.len()})),"indisponible":v.erreur})
}
fn rapport(args: &[String]) -> Reponse<(Value, u8)> {
    let [mode, dossier, suite @ ..] = args else {
        return Err(2);
    };
    let mode = mode.as_str();
    if !matches!(
        mode,
        "inventaire"
            | "rechercher"
            | "usages"
            | "stockage"
            | "doublons"
            | "collections"
            | "classer"
    ) {
        return Err(2);
    }
    let racine = fs::canonicalize(PathBuf::from(dossier)).map_err(|_| 1)?;
    let r = racine.as_path();
    if !r.is_dir()
        || r.iter()
            .any(|s| s.eq_ignore_ascii_case(".originaux") || s.eq_ignore_ascii_case(".classement"))
    {
        return Err(1);
    }
    let reg = catalogue::lire(r).map_err(|_| 1)?;
    let o = arguments(suite, &reg, mode == "classer")?;
    if mode == "collections" {
        let liste: Vec<_> = reg
            .collections
            .keys()
            .skip(o.debut)
            .take(o.limite)
            .collect();
        return Ok((
            json!({"format":"capture-craft/bibliotheque","version":1,"complet":true,"total":reg.collections.len(),"resultats":liste}),
            0,
        ));
    }
    let (fiches, mut incomplets) = liste(r)?;
    if mode == "classer" {
        return classer(r, &reg, &fiches, &o, incomplets);
    }
    let q = o.criteres.preparer();
    let mut index = Index::lire(r);
    let mut comptage = Comptage::default();
    let mut nb = 0;
    let mut lignes = vec![];
    let mut projets = BTreeMap::<String, (usize, u64)>::new();
    let mut vus = BTreeSet::new();
    let mut aspects = vec![];
    let mut absents = 0;
    for (n, f) in fiches.iter().enumerate() {
        let id = reg.identite(&f.cle);
        if !o.ids.is_empty() && !o.ids.contains(&id) {
            continue;
        }
        vus.insert(id.clone());
        let v = index.mettre_a_jour(f, mode == "doublons" || !q.criteres.couleur.is_empty());
        let s = reg.fiches.get(&f.cle);
        let vide = Infos::default();
        let revoir =
            s.is_some_and(|s| s.revoir(&v) || s.usages.iter().any(|u| !u.document.is_file()));
        let res = q.examiner(
            &f.nom,
            &f.projet,
            &f.mois,
            &v,
            s.map_or(&vide, |s| &s.infos),
            revoir,
        );
        if res.incomplet || s.is_some_and(|s| s.usages.iter().any(|u| !u.document.is_file())) {
            incomplets += 1
        }
        if !res.retenu {
            continue;
        }
        if mode == "doublons" {
            if let Some(a) = v.aspect {
                aspects.push((n, id, a));
            }
            continue;
        }
        let mut l = ligne(&id, &v, &reg, f);
        if mode == "stockage" {
            let chemins = catalogue::chemins(r, f, s).map_err(|_| 1)?;
            let volume = comptage.compter(&chemins);
            incomplets += usize::from(volume.incomplet);
            projets.entry(f.projet.clone()).or_default().1 += volume.octets;
            l["volume"] = json!(volume);
            l["protegee"] = json!(catalogue::bilan(r, &reg, f).map_or(true, |b| b.bloque()));
        }
        projets.entry(f.projet.clone()).or_default().0 += 1;
        nb += 1;
        if nb <= o.debut || lignes.len() >= o.limite {
            continue;
        }
        if mode == "usages" {
            l["usages"]=json!(s.into_iter().flat_map(|s|&s.usages).map(|u|json!({"genre":u.genre,"lieu":u.lieu,"version":u.version,"a_revoir":u.revoir(&v.version),"rompu":!u.document.is_file(),"document":empreinte_sha256(u.document.to_string_lossy().as_bytes())})).collect::<Vec<_>>());
        }
        if o.chemins && !v.erreur {
            let sur = f.rendu().is_ok_and(|(png, i)| {
                ccraft_coeur::decoder_png(&png).is_ok_and(|d| {
                    d.image.largeur() == i.largeur()
                        && d.image.hauteur() == i.hauteur()
                        && d.image.octets() == i.octets()
                })
            });
            if sur {
                l["chemin"] = json!(f.cle);
            } else {
                l["chemin"] = Value::Null;
                incomplets += 1;
            }
        }
        lignes.push(l)
    }
    for id in &o.ids {
        absents += usize::from(!vus.contains(id));
    }
    if o.ids.is_empty() {
        absents += reg
            .fiches
            .keys()
            .filter(|cle| !vus.contains(&reg.identite(cle)))
            .count();
    }
    incomplets += absents;
    if mode == "doublons" {
        // Présélection des égalités par empreinte, puis contrôle des octets et des pixels.
        // Une égalité suffit par capture : l'octet passe avant le pixel, sans quoi une copie
        // réencodée cacherait deux fichiers identiques. Pour la proximité, comparer un
        // voisinage borné.
        let mut groupes = BTreeMap::<&str, Vec<usize>>::new();
        for (k, (n, id, a)) in aspects.iter().enumerate() {
            let libre = |j: &usize| !reg.exclusions.contains(&paire(id, &aspects[*j].1));
            let egales = [&a.png, &a.pixels].map(|empreinte| {
                let groupe = groupes.entry(empreinte).or_default();
                let egale = groupe.iter().copied().find(libre);
                groupe.push(k);
                egale
            });
            let premiere = egales.iter().flatten().copied().min().unwrap_or(k);
            let mut trouvees = vec![];
            for j in (k.saturating_sub(24)..k.min(premiere)).filter(libre) {
                if a.distance(&aspects[j].2) <= 120 {
                    trouvees.push((j, Proximite::Similaire));
                }
            }
            for j in egales.into_iter().flatten() {
                let m = aspects[j].0;
                let (Ok((x, i)), Ok((y, h))) = (fiches[*n].rendu(), fiches[m].rendu()) else {
                    incomplets += 1;
                    continue;
                };
                let motif = comparer((&x, &i), (&y, &h));
                trouvees.push((j, motif));
                if motif != Proximite::Similaire {
                    break;
                }
            }
            for (j, motif) in trouvees {
                nb += 1;
                if nb <= o.debut || lignes.len() >= o.limite {
                    continue;
                }
                let (_, autre, b) = &aspects[j];
                lignes.push(json!({"id":id,"autre":autre,"motif":motif,"distance":a.distance(b),"meme_pile":reg.piles.iter().any(|p|p.contains(id)&&p.contains(autre))}));
            }
        }
    }
    let mut avertissements = vec!["usages_connus_uniquement"];
    if incomplets > 0 {
        avertissements.push("donnees_incompletes")
    }
    if mode == "doublons" {
        avertissements.push("similarite_indicative_voisinage_24")
    }
    let projet:Vec<_>=projets.iter().map(|(p,(n,octets))|json!({"projet":p,"captures":n,"octets":if mode=="stockage"{Some(octets)}else{None}})).collect();
    Ok((
        json!({"format":"capture-craft/bibliotheque","version":1,"complet":incomplets==0,"incertains":incomplets,"absents":absents,"total":nb,"debut":o.debut,"limite":o.limite,"projets":projet,"avertissements":avertissements,"resultats":lignes}),
        if incomplets > 0 { 3 } else { 0 },
    ))
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    match rapport(args) {
        Ok((v, code)) => {
            println!("{v}");
            ExitCode::from(code)
        }
        Err(code) => {
            eprintln!(
                "{}",
                if code == 2 {
                    "ccraft bibliotheque : arguments invalides. Voir ccraft aide bibliotheque."
                } else {
                    "ccraft bibliotheque : source indisponible, sélection ou plan périmé."
                }
            );
            println!(
                "{}",
                json!({"format":"capture-craft/bibliotheque","version":1,"complet":false,"erreur":code,"resultats":[]})
            );
            ExitCode::from(code)
        }
    }
}
