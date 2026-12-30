use crate::{anim::position, blueprint::{anim_d_origine, Blueprint}, entrees::{profil, Bouton}, signaux::genre, palette::{Couleur, Palette, MARQUES, ROLES}, usb::Cote};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cotes {
    Deux,
    Gauche,
    Droite,
}

impl Cotes {
    pub fn contient(self, c: Cote) -> bool {
        matches!((self, c), (Self::Deux, _) | (Self::Gauche, Cote::Gauche) | (Self::Droite, Cote::Droite))
    }
}

/// Une image de l'animation. Une LED absente (null) laisse voir l'effet du dessous.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Etape {
    pub ms: u32,
    /// Fondu vers l'étape suivante, sinon passage net.
    pub fondu: bool,
    pub g: [Option<Couleur>; 20],
    pub d: [Option<Couleur>; 20],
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
    pub fn led(&self, p: &Palette, droite: bool, led: usize, t: f32) -> ([f32; 3], f32) {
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
        let lire = |e: &Etape| if droite { e.d[led] } else { e.g[led] }.map(|c| c.rgb(p).map(f32::from));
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
    /// Conditions qui doivent toutes être vraies : « etat:boost », « bouton:gauche:5 », « effet:regle:Nom »,
    /// « effet:bp:id ». Un « ! » devant demande le contraire.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub si: Vec<String>,
    /// Valeur suivie par jauge, dégradé et rebours (sinon vide).
    #[serde(default)]
    pub valeur: String,
    pub anim: String,
    pub cote: Cotes,
    pub zones: Vec<String>,
    pub couleurs: Vec<Couleur>,
    /// Répétitions par seconde ; 0 = automatique (cadence de tir, rythme cardiaque).
    #[serde(default)]
    pub vitesse: f32,
    /// Durée en ms ; 0 = tant que l'état dure.
    #[serde(default)]
    pub duree: u32,
    /// La plus haute passe devant.
    pub priorite: i32,
}

/// Une condition de `Regle::si`, sans son « ! ».
pub enum Condition<'a> {
    Etat(&'a str),
    Bouton(Bouton),
    /// Effet ou blueprint en train de jouer.
    Effet(&'a str),
}

pub fn condition(c: &str) -> Option<(bool, Condition<'_>)> {
    let (voulu, c) = c.strip_prefix('!').map_or((true, c), |c| (false, c));
    let (sorte, x) = c.split_once(':')?;
    Some((voulu, match sorte {
        "etat" if genre(x) == Some('e') => Condition::Etat(x),
        "effet" if x.starts_with("regle:") || x.starts_with("bp:") => Condition::Effet(x),
        "bouton" => {
            let (cote, n) = x.split_once(':')?;
            Condition::Bouton((serde_json::from_value(cote.into()).ok()?, n.parse().ok()?))
        }
        _ => return None,
    }))
}

/// Une ambiance : ce qui est allumé, et la luminosité. Un cran du sélecteur peut la choisir.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub nom: String,
    #[serde(default)]
    pub boutons: Vec<Bouton>,
    pub luminosite: f32,
    /// « regle:Nom » ou « bp:id » → allumé. Ce qui n'y est pas (créé depuis) ne change pas.
    pub effets: BTreeMap<String, bool>,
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
    #[serde(default)]
    pub blueprints: Vec<Blueprint>,
    #[serde(default)]
    pub presets: Vec<Preset>,
    /// Identifiant du dernier preset choisi.
    #[serde(default)]
    pub preset: String,
    #[serde(default)]
    pub preset_suivant: Vec<Bouton>,
    #[serde(default)]
    pub preset_precedent: Vec<Bouton>,
    /// « auto » = celui du vaisseau, sinon un code de constructeur.
    #[serde(default = "auto")]
    pub constructeur: String,
    /// Couleurs de constructeur modifiées par l'utilisateur.
    #[serde(default)]
    pub palettes: BTreeMap<String, BTreeMap<String, Couleur>>,
    /// Renfort des teintes sur les LED (1 = aucun).
    #[serde(default = "teinte")]
    pub teinte: f32,
    /// « auto » = celle du système. Les réglages d'avant ce choix restent en français.
    #[serde(default = "francais")]
    pub langue: String,
    #[serde(default)]
    pub version: u32,
}

pub const LANGUES: [&str; 5] = ["auto", "fr", "en", "de", "es"];

fn francais() -> String {
    "fr".into()
}

const VERSION: u32 = 7;

fn auto() -> String {
    "auto".into()
}

fn teinte() -> f32 {
    1.8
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

pub fn zone_connue(z: &str) -> bool {
    ZONES.iter().any(|x| x.0 == z) || led_seule(z).is_some()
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

pub use crate::systeme::dossier;

/// Premier emplacement habituel qui existe, sinon le premier de la liste.
fn trouver_jeu() -> PathBuf {
    let l = crate::systeme::jeux();
    l.iter().find(|p| p.is_dir()).unwrap_or(&l[0]).clone()
}

impl Config {
    pub fn palette(&self, code: &str) -> Palette {
        let m = MARQUES.iter().find(|m| m.code == code).unwrap_or(&MARQUES[0]);
        let perso = self.palettes.get(&m.code);
        std::array::from_fn(|i| {
            let r = ROLES[i].0;
            perso.and_then(|p| p.get(r)).unwrap_or(&m.couleurs[r]).rgb(&[[0; 3]; 12])
        })
    }

    /// Passe aux nouveaux effets d'origine, en gardant ce que l'utilisateur a changé ou créé.
    fn migrer(&mut self) {
        let anciens: Vec<Regle> = serde_json::from_str(include_str!("anciens.json")).expect("anciens.json");
        let egal = |a: &Regle, b: &Regle| {
            serde_json::to_value(Regle { actif: true, ..a.clone() }).ok() == serde_json::to_value(Regle { actif: true, ..b.clone() }).ok()
        };
        let mut neuves = regles();
        for r in std::mem::take(&mut self.regles) {
            let place = neuves.iter().position(|n| n.nom == r.nom);
            match (anciens.iter().find(|a| egal(a, &r)), place) {
                (Some(a), Some(i)) => {
                    if a.actif != r.actif {
                        neuves[i].actif = r.actif;
                    }
                }
                (Some(_), None) => {}
                (None, Some(i)) => neuves[i] = r,
                (None, None) => neuves.push(r),
            }
        }
        self.regles = neuves;
        self.version = VERSION;
    }

    pub fn animation(&self, anim: &str) -> Option<&Animation> {
        let id = anim.strip_prefix("perso:")?;
        self.animations.iter().find(|a| a.id == id)
    }

    pub fn utiliser(&mut self, id: &str) -> bool {
        let Some(p) = self.presets.iter().find(|p| p.id == id) else { return false };
        for r in &mut self.regles {
            r.actif = p.effets.get(&format!("regle:{}", r.nom)).copied().unwrap_or(r.actif);
        }
        for b in &mut self.blueprints {
            b.actif = p.effets.get(&format!("bp:{}", b.id)).copied().unwrap_or(b.actif);
        }
        self.luminosite = p.luminosite;
        self.preset = id.to_owned();
        true
    }

    /// Le preset que ce bouton demande.
    pub fn preset_du_bouton(&self, b: Bouton) -> Option<String> {
        if let Some(p) = self.presets.iter().find(|p| p.boutons.contains(&b)) {
            return Some(p.id.clone());
        }
        let n = self.presets.len();
        let pas = if self.preset_suivant.contains(&b) { 1 } else if self.preset_precedent.contains(&b) { n.checked_sub(1)? } else { return None };
        let i = self.presets.iter().position(|p| p.id == self.preset);
        // Aucun choisi : « suivant » prend le premier, « précédent » le dernier.
        self.presets.get(i.map_or(if pas == 1 { 0 } else { pas }, |i| (i + pas) % n)).map(|p| p.id.clone())
    }

    pub fn anim_connue(&self, a: &str) -> bool {
        anim_d_origine(a) || self.animation(a).is_some()
    }

    pub fn verifier(&self) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.luminosite) || !(1.0..=600.0).contains(&self.autodestruction_s) {
            return Err("réglage général hors limites".into());
        }
        if self.regles.len() > 200 {
            return Err("trop d'effets".into());
        }
        if self.constructeur != "auto" && !MARQUES.iter().any(|m| m.code == self.constructeur) {
            return Err("constructeur inconnu".into());
        }
        if !LANGUES.contains(&self.langue.as_str()) {
            return Err("langue inconnue".into());
        }
        if !(1.0..=4.0).contains(&self.teinte)
            || self.palettes.iter().any(|(k, p)| {
                !MARQUES.iter().any(|m| m.code == *k)
                    || p.iter().any(|(r, c)| !ROLES.iter().any(|x| x.0 == r) || !matches!(c, Couleur::Fixe(_)))
            })
        {
            return Err("palette invalide".into());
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
        if self.presets.len() > 24 {
            return Err("trop de presets".into());
        }
        for (i, p) in self.presets.iter().enumerate() {
            if p.id.is_empty() || self.presets[..i].iter().any(|x| x.id == p.id) || !(0.0..=1.0).contains(&p.luminosite) {
                return Err(format!("preset « {} » invalide", p.nom));
            }
        }
        if self.blueprints.len() > 60 {
            return Err("trop de blueprints".into());
        }
        for (i, b) in self.blueprints.iter().enumerate() {
            if b.id.is_empty() || self.blueprints[..i].iter().any(|x| x.id == b.id) {
                return Err(format!("blueprint « {} » : identifiant vide ou en double", b.nom));
            }
            b.verifier(&|a| self.anim_connue(a))?;
        }
        for r in &self.regles {
            let e = |m: &str| Err(format!("« {} » : {m}", r.nom));
            if !matches!(genre(&r.quand), Some('e' | 'p')) {
                return e("déclencheur inconnu");
            }
            if genre(&r.quand) == Some('p') && r.duree == 0 {
                return e("un évènement a besoin d'une durée");
            }
            if r.si.len() > 4 || r.si.iter().any(|c| condition(c).is_none()) {
                return e("condition inconnue, ou plus de quatre");
            }
            if !r.valeur.is_empty() && genre(&r.valeur) != Some('v') {
                return e("valeur inconnue");
            }
            if !self.anim_connue(&r.anim) {
                return e("animation inconnue");
            }
            if r.zones.is_empty() || !r.zones.iter().all(|z| zone_connue(z)) {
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
        let dossier_jeu: PathBuf = env::var("STARLED_JEU").map_or_else(|_| trouver_jeu(), PathBuf::from);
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
            blueprints: Vec::new(),
            presets: Vec::new(),
            preset: String::new(),
            preset_suivant: Vec::new(),
            preset_precedent: Vec::new(),
            constructeur: auto(),
            palettes: BTreeMap::new(),
            teinte: teinte(),
            langue: auto(),
            version: VERSION,
        }
    }

    pub fn chemin() -> PathBuf {
        env::var("STARLED_CONFIG").map_or_else(|_| dossier().join("effets.json"), PathBuf::from)
    }

    /// Réglages de l'époque où l'outil s'appelait solr-telemetrie : copiés, l'ancien dossier reste.
    pub fn reprendre_anciens() -> io::Result<()> {
        let (neuf, vieux) = (dossier(), dossier().with_file_name("solr-telemetrie"));
        if env::var_os("STARLED_CONFIG").is_some() || neuf.exists() || !vieux.is_dir() {
            return Ok(());
        }
        fs::create_dir_all(&neuf)?;
        fs::set_permissions(&neuf, fs::metadata(&vieux)?.permissions())?;
        for f in ["effets.json", "phrase"] {
            if vieux.join(f).exists() {
                fs::copy(vieux.join(f), neuf.join(f))?;
            }
        }
        Ok(())
    }

    /// Fichier illisible : on le garde de côté et on repart des réglages d'origine.
    pub fn charger() -> Self {
        let p = Self::chemin();
        let Ok(t) = fs::read_to_string(&p) else { return Self::defaut() };
        match serde_json::from_str::<Self>(&t).map_err(|e| e.to_string()).and_then(|c| c.verifier().map(|_| c)) {
            Ok(mut c) => {
                if c.version < VERSION {
                    let _ = fs::copy(&p, p.with_file_name(format!("effets.avant-v{VERSION}.json")));
                    c.migrer();
                    if let Err(e) = c.enregistrer() {
                        eprintln!("réglages non enregistrés : {e}");
                    }
                }
                c
            }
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
///
/// Un code lisible comme dans un cockpit :
/// - fixe = normal ; ça respire = attente ; ça bouge = une action en cours ; ça clignote = danger ;
/// - une couleur par phase, la même dans tous les vaisseaux : rouge combat, orange missiles, blanc boost,
///   cyan NAV, bleu quantum, violet furtif, vert posé, jaune minage, rose récupération, ambre attention ;
/// - une zone par rôle : boutons = phase, anneau = instrument, dessus = coque, logo = constructeur.
fn regles() -> Vec<Regle> {
    use Cotes::*;
    const TOUT: &str = "pouce logo anneau boutons_gauche boutons_droite";
    const BTN: &str = "boutons_gauche boutons_droite";
    type L = (&'static str, i32, &'static str, &'static str, &'static str, &'static str, Cotes, &'static str, &'static str, f32, u32);
    const BOUCLIER: &str = "200000 ff0000 ff7000 @base:55 @base:55";
    const BOOST: &str = "ff0000 ff0000 ff7000 ffffff ffffff ffffff";
    let l: &[L] = &[
        // Vital : toutes les LED, plus rien d'autre à lire.
        ("Alertes", 100, "Vaisseau détruit", "detruit", "", "explosion", Deux, TOUT, "ffffff ffc040 ff3000 300000", 0.0, 2600),
        ("Alertes", 96, "Mort", "mort", "", "fixe", Deux, TOUT, "300000", 0.0, 0),
        ("Alertes", 95, "À terre", "a_terre", "", "coeur", Deux, TOUT, "ff0000 180000", 0.8, 0),
        ("Alertes", 94, "Réapparition", "reapparition", "", "eveil", Deux, TOUT, "ffffff", 0.0, 2000),
        ("Alertes", 90, "Autodestruction armée", "autodestruction", "rebours", "rebours", Deux, TOUT, "ff0000 180000", 0.0, 0),
        // Danger : ça clignote.
        // Ce qu'il reste après chaque largage, lisible même pendant une alerte missile.
        ("Combat", 83, "Leurres restants", "leurre", "leurres", "jauge", Deux, "boutons_gauche", "ff0000 ff7000 ffb000 ffb000", 0.0, 2500),
        ("Combat", 83, "Brouilleurs restants", "brouilleur", "brouilleurs", "jauge", Deux, "boutons_droite", "ff0000 8000ff 8000ff 8000ff", 0.0, 2500),
        ("Combat", 82, "Missile en approche", "alerte_missile", "", "alterne", Deux, "boutons_gauche boutons_droite logo pouce", "ff0000 000000", 4.0, 0),
        ("Combat", 80, "Bouton appuyé", "bouton", "", "fixe", Deux, "touche", "ffffff", 0.0, 0),
        ("Combat", 78, "Tir des armes", "tir", "", "impulsion", Deux, "pouce", "ffffff 400000", 0.0, 0),
        ("Métiers", 77, "Laser de minage", "tir_minage", "", "etincelles", Deux, "anneau", "ffd000 201800", 9.0, 0),
        ("Métiers", 76, "Rayon de récupération", "tir_recup", "", "rotation", Deux, "anneau", "ff20a0 200010", 1.2, 0),
        // Évènements : un seul éclat, court.
        ("Combat", 74, "Coque touchée", "degat_coque", "", "flash", Deux, TOUT, "ff0000", 0.0, 350),
        ("Combat", 73, "Bouclier touché", "degat_bouclier", "", "flash", Deux, "anneau", "ffffff", 0.0, 250),
        ("Combat", 72, "Leurre largué", "leurre", "", "flash", Deux, BTN, "ffb000", 0.0, 500),
        ("Combat", 71, "Brouilleur largué", "brouilleur", "", "flash", Deux, BTN, "8000ff", 0.0, 500),
        // La mise en route reste celle du constructeur.
        ("Vol", 70, "Vaisseau : allumage", "allumage", "", "entree", Deux, TOUT, "@lumiere @base @accent1 @vif", 0.0, 2600),
        ("Vol", 69, "Vaisseau : extinction", "extinction", "", "extinction", Deux, TOUT, "@lumiere @lumiere:20", 0.0, 1800),
        ("Vol", 68, "Montée à bord", "monte", "", "eveil", Deux, TOUT, "@lumiere:40", 0.0, 1500),
        ("Vol", 67, "Quitte le vaisseau", "descend", "", "extinction", Deux, TOUT, "@lumiere:40", 0.0, 1200),
        ("Combat", 66, "Boucliers rallumés", "bouclier_on", "", "demarrage", Deux, "anneau", "@base", 0.0, 900),
        ("Combat", 66, "Boucliers coupés", "bouclier_off", "", "extinction", Deux, "anneau", "ff0000", 0.0, 700),
        ("Vol", 65, "Passage en SCM", "vers_scm", "", "balayage", Deux, TOUT, "@lumiere", 0.0, 500),
        ("Vol", 65, "Passage en NAV", "vers_nav", "", "balayage", Deux, TOUT, "00c8ff", 0.0, 500),
        ("Vol", 65, "Passage en furtif", "vers_furtif", "", "extinction", Deux, TOUT, "7000ff", 0.0, 900),
        ("Combat", 64, "Change d'armes", "change_armes", "", "flash", Deux, "pouce", "ffffff", 0.0, 300),
        ("Alertes", 63, "Crimestat en hausse", "crime_monte", "", "alterne", Deux, TOUT, "ff0000 0030ff", 3.0, 3000),
        ("Vol", 62, "Décollage", "decollage", "", "balayage", Deux, BTN, "00ff30", 0.0, 700),
        ("Vol", 62, "Atterrissage", "atterrissage", "", "flash", Deux, BTN, "00ff30", 0.0, 700),
        ("Métiers", 61, "Objectif rempli", "objectif", "", "balayage", Deux, TOUT, "00ff30", 0.0, 900),
        ("Métiers", 61, "Argent gagné", "argent_gagne", "", "flash", Deux, "logo", "00ff30", 0.0, 900),
        ("Quantum", 60, "Calibration prête", "cale_quantum", "", "flash", Deux, TOUT, "ffffff 0030ff", 0.0, 500),
        ("Quantum", 59, "Arrivée", "qt_arrivee", "", "explosion", Deux, TOUT, "ffffff ffffff 60a0ff 0030ff 000010", 0.0, 2000),
        ("Quantum", 58, "Départ", "qt_depart", "", "balayage", Deux, TOUT, "ffffff 0030ff", 0.0, 500),
        // Attention : le logo passe à l'ambre, le dessus dit l'état de la coque.
        ("Alertes", 56, "Proximité", "alerte_proximite", "", "clignote", Deux, "logo", "ff7000 000000", 3.0, 0),
        ("Combat", 55, "Arme pas prête", "arme_bloquee", "", "fixe", Deux, "logo", "ff7000", 0.0, 0),
        ("Alertes", 55, "Coque critique", "coque_critique", "", "clignote", Deux, "pouce", "ff0000 000000", 2.0, 0),
        ("Alertes", 54, "Hydrogène bas", "carburant_bas", "", "clignote", Deux, "logo", "ff7000 000000", 0.7, 0),
        ("Alertes", 53, "Oxygène bas", "oxygene_bas", "", "clignote", Deux, "logo pouce", "00a0ff 000000", 1.0, 0),
        // Boost : chaque groupe de boutons se vide avec la réserve, du blanc à l'orange puis au rouge.
        ("Vol", 52, "Boost vide", "boost_critique", "", "clignote", Deux, BTN, "ff0000 000000", 4.0, 0),
        ("Vol", 51, "Boost, boutons gauches", "boost", "reserve_boost", "jauge", Deux, "boutons_gauche", BOOST, 0.0, 0),
        ("Vol", 51, "Boost, boutons droits", "boost", "reserve_boost", "jauge", Deux, "boutons_droite", BOOST, 0.0, 0),
        // Quantum : les boutons respirent pendant la charge, tout file pendant le voyage, tout éclate à l'arrivée.
        ("Quantum", 44, "Voyage, trajet parcouru", "qt_voyage", "qt_trajet", "remplissage", Deux, "anneau", "80b0ff", 0.0, 0),
        ("Quantum", 43, "Voyage, étincelles", "qt_voyage", "", "etincelles", Deux, "anneau", "2050ff 000418", 5.0, 0),
        ("Quantum", 43, "Voyage, boutons", "qt_voyage", "", "defilement", Deux, BTN, "3070ff 000418", 1.3, 0),
        ("Quantum", 42, "Voyage, dessus et logo", "qt_voyage", "", "defilement", Deux, "pouce logo", "3070ff 000418", 1.3, 0),
        ("Quantum", 41, "Calibration, anneau", "qt_alignement", "qt_calibration", "remplissage", Deux, "anneau", "2060ff", 0.0, 0),
        ("Quantum", 40, "Charge, anneau", "qt_alignement", "qt_charge", "jauge", Deux, "anneau", "000e4c", 0.0, 0),
        ("Quantum", 39, "Charge, boutons", "qt_alignement", "", "respiration", Deux, "boutons_gauche boutons_droite pouce logo", "0030c0 000010", 0.3, 0),
        ("Quantum", 38, "Refroidissement", "qt_recharge", "", "respiration", Deux, "anneau", "0030a0 000820", 0.25, 0),
        ("Vol", 37, "Vaisseau éteint", "moteur_coupe", "", "fixe", Deux, "pouce anneau boutons_gauche boutons_droite", "@lumiere:3", 0.0, 0),
        ("Vol", 36, "Train en mouvement", "train_bouge", "", "clignote", Deux, BTN, "ff7000 201000", 1.2, 0),
        ("Vol", 35, "Vaisseau posé", "pose", "", "fixe", Deux, BTN, "00b222", 0.0, 0),
        // Découplé : la phase garde sa couleur, mais seule la moitié extérieure des boutons reste allumée.
        ("Vol", 34, "Mode découplé", "decouple", "", "fixe", Deux, "led:16 led:19 led:7 led:10", "000000", 0.0, 0),
        ("Métiers", 33, "Siège minage", "op_minage", "", "fixe", Deux, BTN, "ffd000", 0.0, 0),
        ("Métiers", 32, "Siège récupération", "op_recup", "", "fixe", Deux, BTN, "ff20a0", 0.0, 0),
        ("Métiers", 31, "Siège scan", "op_scan", "", "balancier", Deux, BTN, "ffffff 080808", 0.5, 0),
        ("Métiers", 30, "Siège ravitaillement", "op_ravitaillement", "hydrogene", "jauge", Deux, "anneau", "ff7000", 0.0, 0),
        ("Combat", 29, "Siège missiles", "op_missile", "", "fixe", Deux, BTN, "ff5000", 0.0, 0),
        ("Combat", 28, "En combat", "en_combat", "", "fixe", Deux, BTN, "ff0000", 0.0, 0),
        // En vol : anneau = les quatre boucliers, dessus = coque, logo = constructeur, boutons = mode.
        ("Combat", 25, "Sans bouclier", "bouclier_coupe", "", "fixe", Deux, "anneau", "200000", 0.0, 0),
        ("Combat", 24, "Bouclier avant", "aux_commandes", "bouclier_avant", "degrade", Deux, "anneau_haut", BOUCLIER, 0.0, 0),
        ("Combat", 23, "Bouclier arrière", "aux_commandes", "bouclier_arriere", "degrade", Deux, "anneau_bas", BOUCLIER, 0.0, 0),
        ("Combat", 22, "Bouclier gauche", "aux_commandes", "bouclier_gauche", "degrade", Deux, "anneau_gauche", BOUCLIER, 0.0, 0),
        ("Combat", 21, "Bouclier droit", "aux_commandes", "bouclier_droite", "degrade", Deux, "anneau_droite", BOUCLIER, 0.0, 0),
        ("Combat", 20, "État de la coque", "aux_commandes", "coque", "degrade", Deux, "pouce", "ff0000 ff0000 ff7000 @base:55 @base:55", 0.0, 0),
        ("Vol", 19, "Logo du constructeur", "aux_commandes", "", "fixe", Deux, "logo", "@lumiere", 0.0, 0),
        ("Vol", 14, "Mode SCM", "mode_scm", "", "fixe", Deux, BTN, "@lumiere:35", 0.0, 0),
        ("Vol", 13, "Mode NAV", "mode_nav", "", "fixe", Deux, BTN, "00c8ff", 0.0, 0),
        ("Vol", 12, "Mode furtif", "mode_furtif", "", "fixe", Deux, BTN, "1c0040", 0.0, 0),
        ("Vol", 10, "À bord, fond", "aux_commandes", "", "fixe", Deux, TOUT, "@lumiere:12", 0.0, 0),
        ("Ambiance", 9, "Chargement", "chargement", "", "helice", Deux, "anneau", "@base @base:5", 0.6, 0),
        ("Ambiance", 9, "Chargement, boutons", "chargement", "", "respiration", Deux, "boutons_gauche boutons_droite pouce logo", "@base:70 @base:5", 0.18, 0),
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
            si: Vec::new(),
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
    fn migration_garde_les_choix() {
        let mut c = Config::defaut();
        c.version = 0;
        c.regles = serde_json::from_str(include_str!("anciens.json")).unwrap();
        let n = |c: &Config, x: &str| c.regles.iter().position(|r| r.nom == x);
        let i = n(&c, "Armistice").unwrap();
        c.regles[i].actif = true;
        let i = n(&c, "Coque touchée").unwrap();
        c.regles[i].duree = 999;
        let mut a = c.regles[0].clone();
        a.nom = "À moi".into();
        c.regles.push(a);
        c.migrer();
        c.verifier().unwrap();
        assert!(c.regles[n(&c, "Armistice").unwrap()].actif);
        assert_eq!(c.regles[n(&c, "Coque touchée").unwrap()].duree, 999);
        assert!(n(&c, "À moi").is_some() && n(&c, "Voyage").is_none() && n(&c, "Voyage, boutons").is_some());
        assert_eq!(c.regles.len(), regles().len() + 1);
        // Les effets quantum de la 0.13.0, jamais remplacés par la 0.13.1.
        assert_eq!(c.regles[n(&c, "Arrivée").unwrap()].anim, "explosion");
        assert_eq!(c.regles[n(&c, "Refroidissement").unwrap()].anim, "respiration");
        assert!(n(&c, "Charge, le reste s'éteint").is_none() && n(&c, "Charge, boutons").is_some());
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
        const P: Palette = [[0; 3]; 12];
        let e = |c: Option<crate::usb::Rgb>, fondu| Etape { ms: 100, fondu, g: [c.map(Couleur::Fixe); 20], d: [None; 20] };
        let mut a = Animation {
            id: "a".into(), nom: "a".into(), boucle: true,
            etapes: vec![e(Some([200, 0, 0]), true), e(Some([0, 100, 0]), false), e(None, true)],
        };
        assert_eq!(a.led(&P, false, 0, 50.0), ([100.0, 50.0, 0.0], 1.0));
        assert_eq!(a.led(&P, false, 0, 199.0), ([0.0, 100.0, 0.0], 1.0));
        assert_eq!(a.led(&P, false, 0, 250.0), ([200.0, 0.0, 0.0], 0.5));
        assert_eq!(a.led(&P, false, 0, 350.0), a.led(&P, false, 0, 50.0));
        assert_eq!(a.led(&P, true, 0, 50.0).1, 0.0);
        a.boucle = false;
        assert_eq!(a.led(&P, false, 0, 9999.0).1, 0.0);
    }

    #[test]
    fn refuse_les_erreurs() {
        let mut c = Config::defaut();
        c.regles[0].quand = "nimporte".into();
        assert!(c.verifier().is_err());
        assert!(serde_json::from_str::<Couleur>("\"#ééé\"").is_err());
    }
}
