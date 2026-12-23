//! Bêta : un seul joystick virtuel qui réunit tous les vrais.
//!
//! Le jeu ne voit qu'un périphérique, toujours le même, quel que soit le port USB des joysticks.
//! Il recopie les gestes du joueur, un pour un. La télémétrie n'y entre jamais.
use crate::{config::dossier, entrees::Bouton, usb::Cote};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, sync::Mutex, time::Instant};

pub const NOM: &str = "Starled Virtual Joystick";
pub const VENDEUR: u16 = 0xF055;
pub const PRODUIT: u16 = 0x5374;
/// Limites d'un périphérique de jeu, côté Windows et Wine.
pub const AXES: usize = 8;
pub const BOUTONS: u16 = 90;
pub const CHAPEAUX: u8 = 4;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Appareil {
    /// Fabricant et modèle : ne dépend pas du port USB.
    pub cle: String,
    pub nom: String,
    pub boutons: u16,
    pub chapeaux: u8,
    pub axes: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub cle: String,
    pub axe: u16,
    #[serde(default)]
    pub inverse: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reglage {
    pub actif: bool,
    /// Dans l'ordre de découverte. On ajoute à la fin : les numéros de bouton ne bougent jamais.
    pub appareils: Vec<Appareil>,
    pub axes: [Option<Source>; AXES],
}

impl Reglage {
    pub fn charger() -> Self {
        fs::read_to_string(dossier().join("virtuel.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn enregistrer(&self) -> std::io::Result<()> {
        fs::create_dir_all(dossier())?;
        let (p, neuf) = (dossier().join("virtuel.json"), dossier().join("virtuel.tmp"));
        fs::write(&neuf, serde_json::to_string_pretty(self)?)?;
        fs::rename(neuf, p)
    }

    /// Retient un appareil jamais vu et place ses axes principaux. Vrai si le réglage a changé.
    pub fn decouvrir(&mut self, a: Appareil) -> bool {
        if self.appareils.iter().any(|b| b.cle == a.cle) {
            return false;
        }
        // Manche : X, Y, torsion. Palonnier, sans bouton : la direction.
        let principaux: &[u16] = if a.boutons == 0 { &[2] } else { &[0, 1, 5] };
        for axe in principaux.iter().filter(|x| a.axes.contains(x)) {
            if let Some(libre) = self.axes.iter_mut().find(|s| s.is_none()) {
                *libre = Some(Source { cle: a.cle.clone(), axe: *axe, inverse: false });
            }
        }
        self.appareils.push(a);
        true
    }

    /// Boutons et chapeaux déjà pris par les appareils placés avant.
    pub fn base(&self, cle: &str) -> Option<(u16, u8)> {
        let i = self.appareils.iter().position(|a| a.cle == cle)?;
        let avant = &self.appareils[..i];
        Some((avant.iter().map(|a| a.boutons).sum(), avant.iter().map(|a| a.chapeaux).sum()))
    }

    /// Numéro (dès 1) sur le joystick virtuel.
    pub fn bouton(&self, cle: &str, n: u16) -> Option<u16> {
        Some(self.base(cle)?.0 + n).filter(|b| (1..=BOUTONS).contains(b))
    }

    /// Le vrai bouton derrière un numéro du joystick virtuel.
    pub fn origine(&self, n: u16) -> Option<Bouton> {
        let mut reste = n.checked_sub(1)?;
        for a in &self.appareils {
            if reste < a.boutons {
                let cote = [Cote::Gauche, Cote::Droite].into_iter().find(|c| a.cle.starts_with(&format!("044f:{}", c.pid())))?;
                return Some((cote, reste + 1));
            }
            reste -= a.boutons;
        }
        None
    }

    pub fn verifier(&self) -> Result<(), String> {
        for s in self.axes.iter().flatten() {
            if !self.appareils.iter().any(|a| a.cle == s.cle && a.axes.contains(&s.axe)) {
                return Err("axe inconnu".into());
            }
        }
        Ok(())
    }

    /// Les 8 axes du joystick virtuel, de 0 à 1, d'après les vrais.
    pub fn sortie(&self, vrais: &BTreeMap<String, BTreeMap<u16, f32>>) -> [f32; AXES] {
        std::array::from_fn(|i| {
            let Some(s) = &self.axes[i] else { return 0.5 };
            let v = vrais.get(&s.cle).and_then(|a| a.get(&s.axe)).copied().unwrap_or(0.5);
            if s.inverse { 1.0 - v } else { v }
        })
    }
}

/// Partagé entre la page et le fil qui recopie les joysticks.
pub struct Etat {
    pub reglage: Reglage,
    pub erreur: String,
    /// Le joystick virtuel existe.
    pub en_marche: bool,
    /// Valeurs des vrais axes, par appareil branché et lisible.
    pub axes: BTreeMap<String, BTreeMap<u16, f32>>,
    /// Branchés mais illisibles sans autorisation.
    pub interdits: Vec<String>,
    /// La page regarde : on lit les axes même si la bêta est éteinte.
    pub vu: Option<Instant>,
}

impl Etat {
    pub fn new() -> Mutex<Self> {
        Mutex::new(Self { reglage: Reglage::charger(), erreur: String::new(), en_marche: false, axes: BTreeMap::new(), interdits: Vec::new(), vu: None })
    }

    pub fn regarde(&self) -> bool {
        self.vu.is_some_and(|t| t.elapsed().as_secs() < 3)
    }

    pub fn json(&self) -> serde_json::Value {
        let rond = |v: f32| (v as f64 * 200.0).round() / 200.0;
        serde_json::json!({
            "possible": cfg!(target_os = "linux"), "actif": self.reglage.actif, "en_marche": self.en_marche, "erreur": self.erreur, "interdits": self.interdits,
            "sources": self.reglage.axes,
            "sortie": self.reglage.sortie(&self.axes).map(rond),
            "appareils": self.reglage.appareils.iter().map(|a| serde_json::json!({
                "cle": a.cle, "nom": a.nom, "boutons": a.boutons, "chapeaux": a.chapeaux, "axes": a.axes,
                "premier": self.reglage.base(&a.cle).map_or(0, |b| b.0) + 1,
                "valeurs": self.axes.get(&a.cle).map(|v| v.iter().map(|(k, x)| (k.to_string(), rond(*x))).collect::<BTreeMap<_, _>>()),
            })).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sol(pid: &str) -> Appareil {
        Appareil { cle: format!("044f:{pid}"), nom: "Solaris Base".into(), boutons: 44, chapeaux: 1, axes: (0..8).collect() }
    }

    fn tout() -> Reglage {
        let mut r = Reglage::default();
        assert!(r.decouvrir(sol("042a")) && r.decouvrir(sol("0422")));
        assert!(r.decouvrir(Appareil { cle: "044f:b679".into(), nom: "T-Rudder".into(), boutons: 0, chapeaux: 0, axes: vec![0, 1, 2] }));
        r
    }

    #[test]
    fn numeros_stables() {
        let mut r = tout();
        assert!(!r.decouvrir(sol("0422")), "rebranché ailleurs : même place");
        assert_eq!((r.bouton("044f:042a", 1), r.bouton("044f:0422", 1), r.bouton("044f:0422", 44)), (Some(1), Some(45), Some(88)));
        assert_eq!((r.origine(24), r.origine(68), r.origine(89)), (Some((Cote::Gauche, 24)), Some((Cote::Droite, 24)), None));
        assert_eq!(r.base("044f:0422"), Some((44, 1)));
        r.decouvrir(sol("ffff"));
        assert_eq!(r.bouton("044f:ffff", 3), None, "au-delà de la limite");
    }

    #[test]
    fn axes_et_retour() {
        let mut r = tout();
        assert_eq!(r.axes.iter().flatten().count(), 7);
        assert_eq!(r.axes[6], Some(Source { cle: "044f:b679".into(), axe: 2, inverse: false }));
        let mut v = BTreeMap::from([("044f:042a".to_owned(), BTreeMap::from([(0, 0.25)]))]);
        assert_eq!(r.sortie(&v)[0], 0.25);
        r.axes[0].as_mut().unwrap().inverse = true;
        assert_eq!(r.sortie(&v)[0], 0.75);
        v.clear();
        assert_eq!(r.sortie(&v), [0.5; 8], "débranché : au centre");
        assert!(r.verifier().is_ok());
        r.axes[7] = Some(Source { cle: "x".into(), axe: 0, inverse: false });
        assert!(r.verifier().is_err());
        assert_eq!(serde_json::from_str::<Reglage>(&serde_json::to_string(&r).unwrap()).unwrap(), r);
    }
}
