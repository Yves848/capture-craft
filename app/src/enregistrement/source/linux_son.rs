//! Le son du bureau sous Linux : ce que joue la sortie par défaut, par le protocole de
//! PulseAudio — que PipeWire parle aussi.
//!
//! La panne gardée ici : **brancher un casque en cours de route**. Le son part alors dans une
//! autre sortie, et celle qu'on écoute se tait sans rien dire. La sortie par défaut se relit
//! chaque seconde, et on suit celle où le son est.

use super::super::depot::Depot;
use super::super::son::{Bloc, CADENCE, VOIES};
use super::Fil;
use crate::langue::tr;
use pulseaudio::protocol::{self as p, Command};
use std::ffi::{CStr, CString};
use std::io::{BufReader, ErrorKind, Read};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// Ce qu'on laisse au serveur de son pour répondre.
const DELAI: Duration = Duration::from_secs(2);
/// La durée d'un morceau de son.
const MORCEAU: u32 = CADENCE / 50;
const OCTETS: usize = 4 * VOIES;

struct Lien {
    prise: BufReader<UnixStream>,
    version: u16,
}

impl Lien {
    fn ouvrir() -> Result<Lien, String> {
        let t = &tr().enregistrement;
        let echec = |e: &dyn std::fmt::Display| (t.son_refuse)(&e.to_string());
        let chemin = pulseaudio::socket_path_from_env().ok_or(t.sans_serveur_de_son)?;
        let prise = UnixStream::connect(chemin).map_err(|e| echec(&e))?;
        prise
            .set_read_timeout(Some(DELAI))
            .and_then(|()| prise.set_write_timeout(Some(DELAI)))
            .map_err(|e| echec(&e))?;
        let mut lien = Lien {
            prise: BufReader::new(prise),
            version: p::MAX_VERSION,
        };
        let cookie = pulseaudio::cookie_path_from_env()
            .and_then(|c| std::fs::read(c).ok())
            .unwrap_or_default();
        let reponse: p::AuthReply = lien.demander(&Command::Auth(p::AuthParams {
            version: p::MAX_VERSION,
            supports_shm: false,
            supports_memfd: false,
            cookie,
        }))?;
        lien.version = p::MAX_VERSION.min(reponse.version);
        let mut nom = p::Props::new();
        nom.set(p::Prop::ApplicationName, c"Capture-Craft");
        let _: p::SetClientNameReply = lien.demander(&Command::SetClientName(nom))?;
        Ok(lien)
    }

    fn demander<T: p::CommandReply>(&mut self, commande: &Command) -> Result<T, String> {
        let echec = |e: p::ProtocolError| (tr().enregistrement.son_refuse)(&e.to_string());
        p::write_command_message(self.prise.get_mut(), 0, commande, self.version).map_err(echec)?;
        let (_, reponse) =
            p::read_reply_message::<T>(&mut self.prise, self.version).map_err(echec)?;
        Ok(reponse)
    }

    fn sortie_par_defaut(&mut self) -> Result<CString, String> {
        self.demander::<p::ServerInfo>(&Command::GetServerInfo)?
            .default_sink_name
            // Sans sortie, PipeWire en nomme une qui n'existe pas, ou une qui ne joue rien.
            .filter(|n| ![&b"@DEFAULT_SINK@"[..], b"auto_null", b""].contains(&n.as_bytes()))
            .ok_or_else(|| tr().enregistrement.sans_sortie_de_son.into())
    }
}

/// Ce que joue une sortie.
struct Ecoute {
    lien: Lien,
    voie: u32,
    horloge: Horloge,
}

impl Ecoute {
    fn de(sortie: &CStr) -> Result<Ecoute, String> {
        let mut lien = Lien::ouvrir()?;
        let info: p::SinkInfo = lien.demander(&Command::GetSinkInfo(p::GetSinkInfo {
            name: Some(sortie.to_owned()),
            ..Default::default()
        }))?;
        let ecoute = info
            .monitor_source_name
            .ok_or(tr().enregistrement.sans_sortie_de_son)?;
        let reponse: p::CreateRecordStreamReply =
            lien.demander(&Command::CreateRecordStream(p::RecordStreamParams {
                sample_spec: p::SampleSpec {
                    format: p::SampleFormat::Float32Le,
                    channels: VOIES as u8,
                    sample_rate: CADENCE,
                },
                channel_map: p::ChannelMap::stereo(),
                source_name: Some(ecoute),
                buffer_attr: p::stream::BufferAttr {
                    max_length: u32::MAX,
                    fragment_size: MORCEAU * OCTETS as u32,
                    ..Default::default()
                },
                flags: p::stream::StreamFlags {
                    adjust_latency: true,
                    // Rester sur cette sortie : c'est nous qui suivons celle par défaut.
                    no_move: true,
                    ..Default::default()
                },
                cvolume: Some(p::ChannelVolume::norm(VOIES as u8)),
                ..Default::default()
            }))?;
        // Le flux se relit souvent : le fil doit voir vite qu'on l'arrête.
        lien.prise
            .get_ref()
            .set_read_timeout(Some(Duration::from_millis(100)))
            .map_err(|e| e.to_string())?;
        Ok(Ecoute {
            lien,
            voie: reponse.channel,
            horloge: Horloge::default(),
        })
    }

    /// Le prochain morceau ; `None` si rien n'est venu, ou si le serveur parlait d'autre chose.
    fn lire(&mut self) -> Result<Option<Bloc>, String> {
        // On n'entame un message que s'il a commencé à venir : un délai passé au milieu
        // décalerait tout ce qui suit.
        match std::io::BufRead::fill_buf(&mut self.lien.prise) {
            Ok([]) => return Err(tr().enregistrement.son_coupe.into()),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Ok(None);
            }
            Err(e) => return Err(e.to_string()),
        }
        let entete = p::read_descriptor(&mut self.lien.prise).map_err(|e| e.to_string())?;
        let mut octets = vec![0; entete.length as usize];
        self.lien
            .prise
            .read_exact(&mut octets)
            .map_err(|e| e.to_string())?;
        if entete.channel == self.voie {
            let echantillons: Vec<f32> = octets
                .as_chunks::<4>()
                .0
                .iter()
                .map(|o| f32::from_le_bytes(*o))
                .collect();
            let nombre = (echantillons.len() / VOIES) as u64;
            return Ok(Some(Bloc {
                quand: self.horloge.dater(Instant::now(), nombre),
                echantillons,
            }));
        }
        let mut lecture = p::TagStructReader::new(&mut octets.as_slice(), self.lien.version)
            .read_enum::<p::CommandTag>();
        match lecture.as_mut() {
            Ok(p::CommandTag::RecordStreamKilled) => Err(tr().enregistrement.son_coupe.into()),
            _ => Ok(None),
        }
    }
}

/// Date les morceaux. Chacun arrive un peu après s'être fait entendre, plus ou moins tard : le
/// moins en retard des dernières secondes dit le vrai, et les autres le suivent. Pas le moins en
/// retard de tous : un flux qui s'ouvre donne parfois son premier morceau d'avance.
#[derive(Default)]
struct Horloge {
    /// Quand le premier échantillon se serait fait entendre, d'après le meilleur morceau de la
    /// seconde de son en cours, et de celle d'avant.
    departs: [Option<Instant>; 2],
    recus: u64,
}

impl Horloge {
    fn dater(&mut self, arrivee: Instant, nombre: u64) -> Instant {
        let duree = |n: u64| Duration::from_nanos(n * 1_000_000_000 / u64::from(CADENCE));
        let vu = arrivee
            .checked_sub(duree(self.recus + nombre))
            .unwrap_or(arrivee);
        let meilleur = |[a, b]: [Option<Instant>; 2]| a.into_iter().chain(b).min();
        // La sortie s'est endormie, puis réveillée : le compte reprend ici.
        if meilleur(self.departs).is_some_and(|d| vu > d + Duration::from_millis(200)) {
            self.departs = [None; 2];
        }
        let seconde = u64::from(CADENCE);
        if self.recus / seconde != (self.recus + nombre) / seconde {
            self.departs = [None, self.departs[0]];
        }
        self.departs[0] = Some(self.departs[0].map_or(vu, |d| d.min(vu)));
        let quand = meilleur(self.departs).unwrap_or(vu) + duree(self.recus);
        self.recus += nombre;
        quand
    }
}

pub fn ouvrir(depot: &Depot) -> Result<Fil, String> {
    let mut serveur = Lien::ouvrir()?;
    let mut sortie = serveur.sortie_par_defaut()?;
    let mut ecoute = Ecoute::de(&sortie)?;
    let depot = depot.clone();
    Fil::lancer("son", move |arret| {
        let mut relue = Instant::now();
        while !arret() {
            match ecoute.lire() {
                Ok(Some(bloc)) => depot.son(bloc),
                Ok(None) => {}
                // La sortie a pu disparaître avec le casque : la suivante la remplace.
                Err(e) => match reprendre(&mut serveur) {
                    Ok((s, suivante)) => (sortie, ecoute) = (s, suivante),
                    Err(_) => return depot.panne_du_son(e),
                },
            }
            if relue.elapsed() >= Duration::from_secs(1) {
                relue = Instant::now();
                if serveur.sortie_par_defaut().is_ok_and(|s| s != sortie) {
                    match reprendre(&mut serveur) {
                        Ok((s, suivante)) => (sortie, ecoute) = (s, suivante),
                        Err(e) => return depot.panne_du_son(e),
                    }
                }
            }
        }
    })
}

/// La sortie par défaut du moment, sur une liaison neuve si l'ancienne ne répond plus.
fn reprendre(serveur: &mut Lien) -> Result<(CString, Ecoute), String> {
    let sortie = match serveur.sortie_par_defaut() {
        Ok(sortie) => sortie,
        Err(_) => {
            std::thread::sleep(Duration::from_millis(300));
            *serveur = Lien::ouvrir()?;
            serveur.sortie_par_defaut()?
        }
    };
    let ecoute = Ecoute::de(&sortie)?;
    Ok((sortie, ecoute))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_morceaux_se_suivent_malgre_leur_retard_et_un_sommeil_se_voit() {
        let t = Instant::now();
        let ms = Duration::from_millis;
        let mut h = Horloge::default();
        // Dix millisecondes de son ; le premier arrive avec 30 ms de retard, les suivants à
        // l'heure.
        assert_eq!(h.dater(t + ms(40), 480), t + ms(30));
        assert_eq!(h.dater(t + ms(20), 480), t + ms(10));
        for n in 2..50 {
            let retard = ms(n % 3 * 15);
            let date = h.dater(t + ms(10 * (n + 1)) + retard, 480);
            let ecart = date.saturating_duration_since(t + ms(10 * n));
            assert!(ecart < ms(3), "{n} : {ecart:?}");
        }
        // Trois secondes de sommeil.
        assert_eq!(h.dater(t + ms(3510), 480), t + ms(3500));
    }

    /// Un flux qui s'ouvre donne parfois son premier morceau d'avance : les suivants ne doivent
    /// pas en rester décalés.
    #[test]
    fn un_premier_morceau_trop_tot_ne_decale_pas_la_suite() {
        let t = Instant::now() + Duration::from_secs(1);
        let ms = Duration::from_millis;
        let mut h = Horloge::default();
        h.dater(t + ms(10) - ms(85), 480);
        for n in 1..300 {
            let date = h.dater(t + ms(10 * (n + 1)), 480);
            if n > 200 {
                assert_eq!(date, t + ms(10 * n), "{n}");
            }
        }
    }
}
