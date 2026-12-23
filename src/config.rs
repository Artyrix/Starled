use crate::{anim::{position, ANIMS}, entrees::{profil, Bouton}, signaux::genre, usb::{Cote, Rgb}};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{collections::BTreeMap, env, fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cotes {
    Deux,
    Gauche,
    Droite,
}

/// Couleur écrite « #RRVVBB » dans le fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hex(pub Rgb);

impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let [r, v, b] = self.0;
        s.serialize_str(&format!("#{r:02x}{v:02x}{b:02x}"))
    }
}

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let t = String::deserialize(d)?;
        let h = t.trim_start_matches('#');
        if h.len() == 6 && h.is_ascii() {
            if let Ok(n) = u32::from_str_radix(h, 16) {
                let [_, r, v, b] = n.to_be_bytes();
                return Ok(Hex([r, v, b]));
            }
        }
        Err(serde::de::Error::custom(format!("couleur invalide : {t}")))
    }
}

/// Une image de l'animation. Une LED absente (null) laisse voir l'effet du dessous.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Etape {
    pub ms: u32,
    /// Fondu vers l'étape suivante, sinon passage net.
    pub fondu: bool,
    pub g: [Option<Hex>; 20],
    pub d: [Option<Hex>; 20],
}

/// Animation créée par l'utilisateur ; un effet la désigne par « perso:<id> ».
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Animation {
    pub id: String,
    pub nom: String,
    pub boucle: bool,
    pub etapes: Vec<Etape>,
}

impl Animation {
    pub fn total(&self) -> f32 {
        self.etapes.iter().map(|e| e.ms as f32).sum()
    }

    /// Couleur et opacité d'une LED à l'instant `t` (ms).
    pub fn led(&self, droite: bool, led: usize, t: f32) -> ([f32; 3], f32) {
        let n = self.etapes.len();
        let total = self.total();
        if n == 0 || total <= 0.0 {
            return ([0.0; 3], 0.0);
        }
        let mut t = if self.boucle { t.rem_euclid(total) } else { t.clamp(0.0, total) };
        let mut i = 0;
        while i + 1 < n && t >= self.etapes[i].ms as f32 {
            t -= self.etapes[i].ms as f32;
            i += 1;
        }
        let e = &self.etapes[i];
        let lire = |e: &Etape| if droite { e.d[led] } else { e.g[led] }.map(|c| c.0.map(f32::from));
        let a = lire(e);
        let suivante = if i + 1 < n { i + 1 } else if self.boucle { 0 } else { i };
        let b = if e.fondu { lire(&self.etapes[suivante]) } else { a };
        let k = (t / e.ms as f32).clamp(0.0, 1.0);
        match (a, b) {
            (Some(a), Some(b)) => (std::array::from_fn(|j| a[j] + (b[j] - a[j]) * k), 1.0),
            (Some(a), None) => (a, 1.0 - k),
            (None, Some(b)) => (b, k),
            (None, None) => ([0.0; 3], 0.0),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Regle {
    pub nom: String,
    pub page: String,
    pub actif: bool,
    /// Identifiant d'un état ou d'un évènement du catalogue.
    pub quand: String,
    /// Valeur suivie par jauge, dégradé et rebours (sinon vide).
    #[serde(default)]
    pub valeur: String,
    pub anim: String,
    pub cote: Cotes,
    pub zones: Vec<String>,
    pub couleurs: Vec<Hex>,
    /// Répétitions par seconde ; 0 = automatique (cadence de tir, rythme cardiaque).
    #[serde(default)]
    pub vitesse: f32,
    /// Durée en ms ; 0 = tant que l'état dure.
    #[serde(default)]
    pub duree: u32,
    /// La plus haute passe devant.
    pub priorite: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub luminosite: f32,
    pub autodestruction_s: f32,
    /// Durée d'appui avant de considérer l'autodestruction armée.
    pub autodestruction_appui_ms: u32,
    /// N'anime le tir que si le jeu dit qu'une arme est prête (surchauffe, armistice…).
    pub tir_arme_prete: bool,
    pub dossier_jeu: PathBuf,
    /// tir, autodestruction, perso1 à perso4
    pub touches: BTreeMap<String, Vec<Bouton>>,
    pub regles: Vec<Regle>,
    #[serde(default)]
    pub animations: Vec<Animation>,
}

pub const TOUCHES: [&str; 6] = ["tir", "autodestruction", "perso1", "perso2", "perso3", "perso4"];
pub const PAGES: [&str; 6] = ["Combat", "Alertes", "Vol", "Quantum", "Métiers", "Ambiance"];
pub const ZONES: &[(&str, &str, &[u8])] = &[
    ("pouce", "Dessus (pouce)", &[0x00]),
    ("logo", "Logo", &[0x01, 0x02, 0x03]),
    ("anneau", "Anneau", &[0x04, 0x05, 0x06, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F]),
    ("anneau_haut", "Anneau haut", &[0x0F, 0x04, 0x05]),
    ("anneau_bas", "Anneau bas", &[0x0B, 0x0C, 0x0D]),
    ("anneau_gauche", "Anneau gauche", &[0x0E]),
    ("anneau_droite", "Anneau droite", &[0x06]),
    ("boutons_gauche", "Boutons 5 à 8", &[0x11, 0x10, 0x12, 0x13]),
    ("boutons_droite", "Boutons 16 à 19", &[0x07, 0x08, 0x0A, 0x09]),
    ("touche", "Bouton appuyé", &[]),
];

/// Zone « led:N » : une seule LED.
fn led_seule(z: &str) -> Option<u8> {
    z.strip_prefix("led:")?.parse().ok().filter(|l| *l < 20)
}

pub fn leds(zones: &[String], appuyes: &[u8]) -> Vec<u8> {
    let mut v: Vec<u8> = Vec::new();
    for z in zones {
        if z == "touche" {
            v.extend(appuyes);
        } else if let Some(x) = ZONES.iter().find(|x| x.0 == z) {
            v.extend(x.2);
        } else if let Some(l) = led_seule(z) {
            v.push(l);
        }
    }
    v.sort_by(|a, b| {
        let (p, q) = (position(*a), position(*b));
        (p.1, p.0).partial_cmp(&(q.1, q.0)).unwrap()
    });
    v.dedup();
    v
}

impl Config {
    pub fn animation(&self, anim: &str) -> Option<&Animation> {
        let id = anim.strip_prefix("perso:")?;
        self.animations.iter().find(|a| a.id == id)
    }

    pub fn verifier(&self) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.luminosite) || !(1.0..=600.0).contains(&self.autodestruction_s) {
            return Err("réglage général hors limites".into());
        }
        if self.regles.len() > 200 {
            return Err("trop d'effets".into());
        }
        if self.animations.len() > 60 {
            return Err("trop d'animations".into());
        }
        for (i, a) in self.animations.iter().enumerate() {
            let e = |m: &str| Err(format!("animation « {} » : {m}", a.nom));
            if a.id.is_empty() || self.animations[..i].iter().any(|b| b.id == a.id) {
                return e("identifiant vide ou en double");
            }
            if a.etapes.is_empty() || a.etapes.len() > 60 {
                return e("il faut 1 à 60 étapes");
            }
            if a.etapes.iter().any(|x| !(20..=10_000).contains(&x.ms)) {
                return e("durée d'étape hors limites");
            }
        }
        for r in &self.regles {
            let e = |m: &str| Err(format!("« {} » : {m}", r.nom));
            if !matches!(genre(&r.quand), Some('e' | 'p')) {
                return e("déclencheur inconnu");
            }
            if genre(&r.quand) == Some('p') && r.duree == 0 {
                return e("un évènement a besoin d'une durée");
            }
            if !r.valeur.is_empty() && genre(&r.valeur) != Some('v') {
                return e("valeur inconnue");
            }
            if !ANIMS.iter().any(|a| a.0 == r.anim) && self.animation(&r.anim).is_none() {
                return e("animation inconnue");
            }
            if r.zones.is_empty() || r.zones.iter().any(|z| !ZONES.iter().any(|x| x.0 == z) && led_seule(z).is_none()) {
                return e("zone inconnue ou absente");
            }
            if r.couleurs.is_empty() || r.couleurs.len() > 6 {
                return e("il faut 1 à 6 couleurs");
            }
            if !(0.0..=20.0).contains(&r.vitesse) || r.duree > 60_000 {
                return e("vitesse ou durée hors limites");
            }
        }
        Ok(())
    }

    pub fn defaut() -> Self {
        let dossier_jeu: PathBuf = env::var("SOLR_JEU").map_or_else(
            |_| PathBuf::from(env::var("HOME").unwrap_or_default()).join(
                "Jeux/StarCitizen/star-citizen/drive_c/Program Files/Roberts Space Industries/StarCitizen/LIVE",
            ),
            PathBuf::from,
        );
        let mut tir = vec![(Cote::Droite, 1)];
        tir.extend(profil(&dossier_jeu, &[
            "v_attack1", "v_attack1_group1", "v_attack_all", "v_attack_group1", "v_attack_group2",
            "v_weapon_preset_attack", "v_toggle_mining_laser_fire", "v_salvage_toggle_fire_focused",
        ]));
        tir.dedup();
        let touches = TOUCHES
            .iter()
            .map(|t| {
                let b = match *t {
                    "tir" => tir.clone(),
                    "autodestruction" => profil(&dossier_jeu, &["v_self_destruct"]),
                    _ => Vec::new(),
                };
                (t.to_string(), b)
            })
            .collect();
        Self {
            luminosite: 1.0,
            autodestruction_s: 30.0,
            autodestruction_appui_ms: 800,
            tir_arme_prete: true,
            dossier_jeu,
            touches,
            regles: regles(),
            animations: Vec::new(),
        }
    }

    pub fn chemin() -> PathBuf {
        env::var("SOLR_CONFIG").map_or_else(
            |_| PathBuf::from(env::var("HOME").unwrap_or_default()).join(".config/solr-telemetrie/effets.json"),
            PathBuf::from,
        )
    }

    /// Fichier illisible : on le garde de côté et on repart des réglages d'origine.
    pub fn charger() -> Self {
        let p = Self::chemin();
        let Ok(t) = fs::read_to_string(&p) else { return Self::defaut() };
        match serde_json::from_str::<Self>(&t).map_err(|e| e.to_string()).and_then(|c| c.verifier().map(|_| c)) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Réglages illisibles ({e}), copie gardée dans effets.json.casse");
                let _ = fs::copy(&p, p.with_extension("json.casse"));
                Self::defaut()
            }
        }
    }

    pub fn enregistrer(&self) -> io::Result<()> {
        let p = Self::chemin();
        if let Some(d) = p.parent() {
            fs::create_dir_all(d)?;
        }
        let t = p.with_extension("json.tmp");
        fs::write(&t, serde_json::to_string_pretty(self)?)?;
        fs::rename(t, p)
    }
}

/// Effets d'origine : (page, priorité, nom, quand, valeur, animation, côté, zones, couleurs, vitesse, durée)
fn regles() -> Vec<Regle> {
    use Cotes::*;
    const TOUT: &str = "pouce logo anneau boutons_gauche boutons_droite";
    const BTN: &str = "boutons_gauche boutons_droite";
    type L = (&'static str, i32, &'static str, &'static str, &'static str, &'static str, Cotes, &'static str, &'static str, f32, u32);
    let l: &[L] = &[
        ("Alertes", 100, "Vaisseau détruit", "detruit", "", "explosion", Deux, TOUT, "ffffff ffc040 ff3000 300000", 0.0, 2600),
        ("Alertes", 96, "Mort", "mort", "", "respiration", Deux, TOUT, "700000 080000", 0.25, 0),
        ("Alertes", 95, "À terre", "a_terre", "", "coeur", Deux, TOUT, "ff0000 180000", 0.8, 0),
        ("Alertes", 90, "Autodestruction armée", "autodestruction", "rebours", "rebours", Deux, TOUT, "ff0000 180000", 0.0, 0),
        ("Combat", 82, "Missile en approche", "alerte_missile", "", "clignote", Deux, BTN, "ff00a0 000000", 5.0, 0),
        ("Combat", 80, "Bouton appuyé", "bouton", "", "fixe", Deux, "touche", "ffffff", 0.0, 0),
        ("Combat", 78, "Tir des armes", "tir", "", "impulsion", Deux, "pouce logo", "ffd060 501000", 0.0, 0),
        ("Métiers", 77, "Laser de minage", "tir_minage", "", "etincelles", Deux, "pouce logo anneau", "fff0a0 a04000", 9.0, 0),
        ("Métiers", 76, "Rayon de récupération", "tir_recup", "", "rotation", Deux, "pouce logo anneau", "60ffc0 003020", 1.5, 0),
        ("Combat", 74, "Coque touchée", "degat_coque", "", "flash", Deux, "anneau boutons_gauche boutons_droite", "ff0000", 0.0, 450),
        ("Combat", 73, "Bouclier touché", "degat_bouclier", "", "flash", Deux, "anneau", "e0f0ff 3090ff", 0.0, 350),
        ("Combat", 72, "Leurre largué", "leurre", "", "flash", Deux, "boutons_gauche logo", "ffa020 ff3000", 0.0, 700),
        ("Combat", 71, "Brouilleur largué", "brouilleur", "", "flash", Deux, "boutons_droite logo", "20ffff 0040ff", 0.0, 700),
        ("Vol", 66, "Passage en SCM", "vers_scm", "", "balayage", Deux, TOUT, "ffa030 802000", 0.0, 700),
        ("Vol", 65, "Passage en NAV", "vers_nav", "", "balayage", Deux, TOUT, "60b0ff 0020a0", 0.0, 700),
        ("Vol", 64, "Passage en furtif", "vers_furtif", "", "balayage", Deux, TOUT, "c060ff 300060", 0.0, 900),
        ("Vol", 70, "Vaisseau : allumage", "allumage", "", "demarrage", Deux, TOUT, "0040ff 40a0ff ffffff", 0.0, 2600),
        ("Vol", 69, "Vaisseau : extinction", "extinction", "", "extinction", Deux, TOUT, "ff9040 802000", 0.0, 2200),
        ("Vol", 68, "Montée à bord", "monte", "", "initialisation", Deux, TOUT, "ff8020 ffd080 80d0ff", 0.0, 3000),
        ("Vol", 67, "Quitte le vaisseau", "descend", "", "extinction", Deux, TOUT, "60a0ff 303840", 0.0, 1500),
        ("Vol", 61, "Décollage", "decollage", "", "balayage", Deux, "anneau logo pouce", "80ffd0 006040", 0.0, 900),
        ("Vol", 60, "Atterrissage", "atterrissage", "", "flash", Deux, "anneau logo", "40ff80 008040", 0.0, 900),
        ("Combat", 70, "Boucliers rallumés", "bouclier_on", "", "demarrage", Deux, "anneau", "0030a0 60c0ff", 0.0, 1200),
        ("Combat", 69, "Boucliers coupés", "bouclier_off", "", "extinction", Deux, "anneau", "0060ff ff3000", 0.0, 1000),
        ("Combat", 68, "Change d'armes", "change_armes", "", "flash", Droite, "boutons_droite logo", "ffe080 804000", 0.0, 400),
        ("Quantum", 59, "Calibration prête", "cale_quantum", "", "flash", Deux, "anneau pouce", "ffffff 60e0ff", 0.0, 500),
        ("Alertes", 94, "Réapparition", "reapparition", "", "initialisation", Deux, TOUT, "ff2020 ffffff", 0.0, 2500),
        ("Alertes", 62, "Crimestat en hausse", "crime_monte", "", "alterne", Deux, TOUT, "ff0000 0030ff", 3.0, 3000),
        ("Quantum", 58, "Arrivée", "qt_arrivee", "", "explosion", Deux, TOUT, "ffffff 80c0ff 0040c0", 0.0, 1300),
        ("Quantum", 57, "Départ", "qt_depart", "", "balayage", Deux, TOUT, "ffffff 40a0ff", 0.0, 600),
        ("Quantum", 56, "Voyage", "qt_voyage", "", "rotation", Deux, "anneau pouce", "a0d8ff 001040", 1.6, 0),
        ("Quantum", 55, "Trajet parcouru", "qt_voyage", "qt_trajet", "jauge", Deux, BTN, "0050ff a0e0ff", 0.0, 0),
        ("Quantum", 54, "Calibration", "qt_alignement", "qt_calibration", "jauge", Deux, "anneau", "0030a0 60e0ff", 0.0, 0),
        ("Quantum", 53, "Charge", "qt_alignement", "qt_charge", "degrade", Deux, "pouce", "001030 40c0ff", 0.0, 0),
        ("Alertes", 52, "Proximité", "alerte_proximite", "", "clignote", Deux, "logo", "ffe000 000000", 4.0, 0),
        ("Alertes", 51, "Coque critique", "coque_critique", "", "clignote", Deux, "logo pouce", "ff0000 000000", 2.5, 0),
        ("Alertes", 50, "Hydrogène bas", "carburant_bas", "", "respiration", Gauche, "logo", "ff9000 100800", 1.0, 0),
        ("Alertes", 49, "Oxygène bas", "oxygene_bas", "", "respiration", Deux, "logo pouce", "00a0ff 000810", 1.5, 0),
        ("Vol", 47, "Boost vide", "boost_critique", "", "clignote", Gauche, "pouce", "ff2000 000000", 6.0, 0),
        ("Vol", 46, "Boost", "boost", "reserve_boost", "degrade", Gauche, "pouce", "ff2000 ff9000 ffffff", 0.0, 0),
        ("Vol", 45, "Train en mouvement", "train_bouge", "", "clignote", Gauche, "boutons_gauche", "ffb000 000000", 2.5, 0),
        ("Vol", 44, "Vaisseau posé", "pose", "", "fixe", Gauche, "boutons_gauche", "00a040", 0.0, 0),
        ("Vol", 43, "Mode découplé", "decouple", "", "fixe", Gauche, "boutons_droite", "c0c000", 0.0, 0),
        ("Métiers", 38, "Siège minage", "op_minage", "", "respiration", Deux, BTN, "ff9000 402000", 0.4, 0),
        ("Métiers", 37, "Siège récupération", "op_recup", "", "respiration", Deux, BTN, "20ffa0 003020", 0.4, 0),
        ("Métiers", 36, "Siège scan", "op_scan", "", "rotation", Deux, BTN, "40ffff 002828", 0.7, 0),
        ("Combat", 35, "Siège missiles", "op_missile", "", "respiration", Deux, BTN, "ff0060 300010", 0.8, 0),
        ("Métiers", 34, "Argent gagné", "argent_gagne", "", "flash", Deux, "logo pouce", "40ff60", 0.0, 1000),
        ("Métiers", 33, "Objectif rempli", "objectif", "", "balayage", Deux, TOUT, "80ff80 008030", 0.0, 1000),
        ("Vol", 30, "Vaisseau éteint", "moteur_coupe", "", "respiration", Deux, TOUT, "301400 100800", 0.2, 0),
        ("Combat", 24, "Bouclier avant", "aux_commandes", "bouclier_avant", "degrade", Deux, "anneau_haut", "000000 c00000 ff6000 4060a0 0060ff", 0.0, 0),
        ("Combat", 23, "Bouclier arrière", "aux_commandes", "bouclier_arriere", "degrade", Deux, "anneau_bas", "000000 c00000 ff6000 4060a0 0060ff", 0.0, 0),
        ("Combat", 22, "Bouclier gauche", "aux_commandes", "bouclier_gauche", "degrade", Deux, "anneau_gauche", "000000 c00000 ff6000 4060a0 0060ff", 0.0, 0),
        ("Combat", 21, "Bouclier droit", "aux_commandes", "bouclier_droite", "degrade", Deux, "anneau_droite", "000000 c00000 ff6000 4060a0 0060ff", 0.0, 0),
        ("Combat", 20, "État de la coque", "aux_commandes", "coque", "degrade", Deux, "logo pouce", "ff0000 ff5000 ffc000 00e030", 0.0, 0),
        ("Vol", 14, "Mode SCM", "mode_scm", "", "fixe", Deux, BTN, "803000", 0.0, 0),
        ("Vol", 13, "Mode NAV", "mode_nav", "", "fixe", Deux, BTN, "003080", 0.0, 0),
        ("Vol", 12, "Mode furtif", "mode_furtif", "", "respiration", Deux, BTN, "500080 100018", 0.3, 0),
        ("Ambiance", 9, "Chargement", "chargement", "", "rotation", Deux, "anneau", "4080ff 000818", 0.8, 0),
        ("Ambiance", 8, "En EVA", "eva", "", "respiration", Deux, TOUT, "0060a0 000818", 0.2, 0),
        ("Ambiance", 7, "Cœur à pied", "a_pied", "", "coeur", Deux, "pouce logo", "c00010 100000", 0.0, 0),
        ("Ambiance", 6, "Armistice", "armistice", "", "fixe", Deux, "anneau", "003010", 0.0, 0),
        ("Ambiance", 4, "Repos, blanc tamisé", "hors_vaisseau", "", "fixe", Deux, TOUT, "38342c", 0.0, 0),
        ("Ambiance", 3, "Jeu non relié", "jeu_absent", "", "respiration", Deux, "anneau logo pouce", "002860 000408", 0.15, 0),
        ("Ambiance", 0, "Fond", "toujours", "", "fixe", Deux, TOUT, "000818", 0.0, 0),
    ];
    l.iter()
        .map(|x| Regle {
            page: x.0.into(),
            priorite: x.1,
            nom: x.2.into(),
            // Hors du vaisseau, le blanc tamisé reste calme ; ces effets s'activent au choix.
            actif: !["En EVA", "Cœur à pied", "Armistice", "Jeu non relié"].contains(&x.2),
            quand: x.3.into(),
            valeur: x.4.into(),
            anim: x.5.into(),
            cote: x.6,
            zones: x.7.split(' ').map(Into::into).collect(),
            couleurs: x.8.split(' ')
                .map(|h| serde_json::from_value(h.into()).expect("couleur d'origine"))
                .collect(),
            vitesse: x.9,
            duree: x.10,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origine_valide_et_relisible() {
        let c = Config::defaut();
        c.verifier().unwrap();
        let t = serde_json::to_string(&c).unwrap();
        let d: Config = serde_json::from_str(&t).unwrap();
        assert_eq!(serde_json::to_string(&d).unwrap(), t);
        assert!(c.regles.iter().all(|r| PAGES.contains(&r.page.as_str())));
        // Un évènement sans durée ne s'afficherait jamais.
        assert!(c.regles.iter().all(|r| genre(&r.quand) != Some('p') || r.duree > 0));
    }

    #[test]
    fn anciens_reglages_sans_animations() {
        let mut v = serde_json::to_value(Config::defaut()).unwrap();
        v.as_object_mut().unwrap().remove("animations");
        serde_json::from_value::<Config>(v).unwrap().verifier().unwrap();
    }

    #[test]
    fn zones_led_par_led() {
        assert_eq!(leds(&["led:3".into(), "pouce".into()], &[]), [0, 3]);
        let mut c = Config::defaut();
        c.regles[0].zones = vec!["led:19".into()];
        c.verifier().unwrap();
        c.regles[0].zones = vec!["led:20".into()];
        assert!(c.verifier().is_err());
        c.regles[0].zones = vec!["pouce".into()];
        c.regles[0].anim = "perso:absente".into();
        assert!(c.verifier().is_err());
    }

    #[test]
    fn animation_etape_par_etape() {
        let e = |c: Option<Rgb>, fondu| Etape { ms: 100, fondu, g: [c.map(Hex); 20], d: [None; 20] };
        let mut a = Animation {
            id: "a".into(), nom: "a".into(), boucle: true,
            etapes: vec![e(Some([200, 0, 0]), true), e(Some([0, 100, 0]), false), e(None, true)],
        };
        assert_eq!(a.led(false, 0, 50.0), ([100.0, 50.0, 0.0], 1.0));
        assert_eq!(a.led(false, 0, 199.0), ([0.0, 100.0, 0.0], 1.0));
        assert_eq!(a.led(false, 0, 250.0), ([200.0, 0.0, 0.0], 0.5));
        assert_eq!(a.led(false, 0, 350.0), a.led(false, 0, 50.0));
        assert_eq!(a.led(true, 0, 50.0).1, 0.0);
        a.boucle = false;
        assert_eq!(a.led(false, 0, 9999.0).1, 0.0);
    }

    #[test]
    fn refuse_les_erreurs() {
        let mut c = Config::defaut();
        c.regles[0].quand = "nimporte".into();
        assert!(c.verifier().is_err());
        assert!(serde_json::from_str::<Hex>("\"#ééé\"").is_err());
    }
}
