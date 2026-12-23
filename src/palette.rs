//! Couleurs de cockpit par constructeur, relevées dans les fichiers de Star Citizen 5.0
//! (BuildingBlocks_Style, colorStyles) ; éclairages : lampes des cockpits (ObjectContainers).
use crate::usb::Rgb;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{collections::BTreeMap, sync::LazyLock};

pub const ROLES: [(&str, &str); 12] = [
    ("base", "Principale"), ("positif", "Positif"), ("alerte", "Alerte"), ("critique", "Critique"),
    ("accent1", "Accent 1"), ("accent2", "Accent 2"), ("vif", "Vive"), ("choisi", "Sélection"),
    ("lumiere", "Éclairage"), ("lumiere2", "Éclairage 2"),
    ("eteint", "Éteint"), ("fond", "Fond"),
];

pub type Palette = [Rgb; 12];

/// « #RRVVBB », ou « @role » / « @role:30 » : couleur du constructeur, à 30 %.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Couleur {
    Fixe(Rgb),
    Role(u8, u8),
}

impl Couleur {
    pub fn rgb(self, p: &Palette) -> Rgb {
        match self {
            Self::Fixe(c) => c,
            Self::Role(r, pct) => p[r as usize].map(|v| (v as u32 * pct as u32 / 100) as u8),
        }
    }

    fn lire(t: &str) -> Option<Self> {
        if let Some(r) = t.strip_prefix('@') {
            let (nom, pct) = r.split_once(':').unwrap_or((r, "100"));
            let i = ROLES.iter().position(|x| x.0 == nom)?;
            return Some(Self::Role(i as u8, pct.parse().ok().filter(|p| *p <= 100)?));
        }
        let h = t.strip_prefix('#').unwrap_or(t);
        if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let [_, r, v, b] = u32::from_str_radix(h, 16).ok()?.to_be_bytes();
        Some(Self::Fixe([r, v, b]))
    }
}

impl Serialize for Couleur {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&match *self {
            Self::Fixe([r, v, b]) => format!("#{r:02x}{v:02x}{b:02x}"),
            Self::Role(r, 100) => format!("@{}", ROLES[r as usize].0),
            Self::Role(r, p) => format!("@{}:{p}", ROLES[r as usize].0),
        })
    }
}

impl<'de> Deserialize<'de> for Couleur {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let t = String::deserialize(d)?;
        Self::lire(&t).ok_or_else(|| serde::de::Error::custom(format!("couleur invalide : {t}")))
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Marque {
    pub code: String,
    pub nom: String,
    pub couleurs: BTreeMap<String, Couleur>,
    pub esprit: String,
    /// Animation en boucle propre à la marque, et son rythme.
    pub signature: String,
    pub rythme: f32,
    /// Animation de mise en route.
    pub entree: String,
}

pub static MARQUES: LazyLock<Vec<Marque>> =
    LazyLock::new(|| serde_json::from_str(include_str!("palettes.json")).expect("palettes.json"));

/// Constructeur d'après la classe du vaisseau (« RSI_Perseus »).
pub fn code(classe: &str) -> Option<&'static str> {
    let c = classe.to_uppercase();
    let a = |l: &[&str]| l.iter().any(|m| c.contains(m));
    let prefixe = match c.split('_').next().unwrap_or("") {
        // Même vaisseau, autre cockpit : relevé dans les fiches de chaque vaisseau.
        "RSI" if a(&["APOLLO", "GALAXY", "HERMES", "METEOR", "PERSEUS", "SALVATION", "SKYLARK"]) => "RSI2",
        "ORIG" if a(&["_M60"]) => "ORIG2",
        "MISC" if a(&["_FURY", "_RAZOR"]) => "MRAI1",
        // Répliques Esperia : la direction artistique est celle du peuple d'origine.
        "ESPR" if a(&["_BLADE", "_GLAIVE", "_SCYTHE", "_STINGER", "_MAULER"]) => "VNCL",
        "DRAK" if a(&["_BUCCANEER", "_VULTURE"]) => "DRAK2",
        "XIAN" => "XNAA",
        x => return MARQUES.iter().find(|m| m.code == x).map(|m| m.code.as_str()),
    };
    MARQUES.iter().find(|m| m.code == prefixe).map(|m| m.code.as_str())
}

/// Les LED délavent les teintes pastel : on accentue la teinte sans toucher à la luminosité.
pub fn pour_led(c: Rgb, force: f32) -> Rgb {
    let m = c.into_iter().max().unwrap_or(0) as f32;
    if m == 0.0 {
        return c;
    }
    c.map(|v| (m * (v as f32 / m).powf(force)).round() as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marques_completes() {
        assert_eq!(MARQUES.len(), 23);
        assert!(MARQUES.iter().all(|m| ROLES.iter().all(|r| m.couleurs.contains_key(r.0))));
        for m in MARQUES.iter() {
            assert!(m.rythme > 0.0 && !m.esprit.is_empty());
            for a in [&m.signature, &m.entree] {
                assert!(crate::anim::ANIMS.iter().any(|x| x.0 == a), "{a}");
            }
        }
        for (c, a) in [
            ("CRUS_Spirit_C1", "CRUS"), ("RSI_Perseus", "RSI2"), ("RSI_Zeus_CL", "RSI"), ("MISC_Razor_EX", "MRAI1"),
            ("ORIG_m60", "ORIG2"), ("XIAN_Scout", "XNAA"), ("aegs_gladius", "AEGS"), ("ESPR_Talon", "ESPR"),
            ("ESPR_Stinger", "VNCL"), ("VNCL_Glaive", "VNCL"), ("GAMA_Railen", "GAMA"), ("BANU_Defender", "BANU"), ("DRAK_Vulture", "DRAK2"),
        ] {
            assert_eq!(code(c), Some(a));
        }
        assert_eq!(code("TRUC_Machin"), None);
    }

    #[test]
    fn couleurs_de_role() {
        let lire = |t: &str| serde_json::from_value::<Couleur>(t.into());
        let mut p = [[0; 3]; 12];
        p[4] = [200, 100, 50];
        assert_eq!(lire("@accent1:50").unwrap().rgb(&p), [100, 50, 25]);
        assert_eq!(serde_json::to_string(&lire("@accent1:50").unwrap()).unwrap(), "\"@accent1:50\"");
        assert_eq!(serde_json::to_string(&lire("@accent1").unwrap()).unwrap(), "\"@accent1\"");
        for x in ["@rien", "@base:101", "#12", "ééé", "@base:x"] {
            assert!(lire(x).is_err(), "{x}");
        }
        assert_eq!(pour_led([255, 255, 255], 1.8), [255; 3]);
        assert_eq!(pour_led([0, 0, 0], 1.8), [0; 3]);
        let v = pour_led([171, 167, 213], 1.8);
        assert!(v[2] == 213 && v[1] < 167);
    }
}
