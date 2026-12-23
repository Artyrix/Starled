//! De la télémétrie aux couleurs. Aucune entrée/sortie ici.
use crate::usb::{Image, Rgb};
use sc_telemetry_proto::v1::{TelemetryStreamResponse, VehicleMasterMode};
use std::time::{Duration, Instant};

const LOGO: [u8; 3] = [0x01, 0x02, 0x03];
const AVANT: [u8; 3] = [0x0F, 0x04, 0x05];
const ARRIERE: [u8; 3] = [0x0B, 0x0C, 0x0D];
const GAUCHE: [u8; 1] = [0x0E];
const DROITE: [u8; 1] = [0x06];
const BOUTONS: [u8; 8] = [0x07, 0x08, 0x09, 0x0A, 0x10, 0x11, 0x12, 0x13];
const FLASH: Duration = Duration::from_millis(350);
/// Demi-période des clignotements.
const CLIGNO_MS: u128 = 250;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vaisseau {
    pub nom: String,
    pub coque: Option<f32>,
    /// Avant, arrière, gauche, droite.
    pub boucliers: Option<[f32; 4]>,
    pub bouclier_allume: bool,
    pub impact: bool,
    pub missile: bool,
    pub allume: bool,
    pub mode: i32,
}

pub fn extraire(f: &TelemetryStreamResponse) -> Option<Vaisseau> {
    let s = f.vehicle.as_ref()?.state.as_ref()?;
    let faces = s.shields.as_ref().map(|b| match b.faces[..] {
        [av, ar, g, d, ..] => [av, ar, g, d],
        [av, ar] => [av, ar, (av + ar) / 2.0, (av + ar) / 2.0],
        [x] => [x; 4],
        _ => [b.level; 4],
    });
    let actif = |v: i32| v >= 3; // MINOR_FLASHING à MAJOR_ON
    let a = s.annunciators.as_ref();
    let p = s.power.as_ref();
    Some(Vaisseau {
        nom: s.name.clone(),
        coque: s.health,
        boucliers: faces,
        bouclier_allume: p.is_none_or(|p| p.shield_generators),
        impact: a.is_some_and(|a| actif(a.hit)),
        missile: a.is_some_and(|a| actif(a.misl)),
        allume: p.is_none_or(|p| p.powerplants),
        mode: s.master_mode.as_ref().map_or(0, |m| m.mode),
    })
}

#[derive(Default)]
pub struct Moteur {
    v: Option<Vaisseau>,
    flash_coque: Option<Instant>,
    flash_bouclier: Option<Instant>,
}

impl Moteur {
    /// Prend un nouvel état et renvoie les évènements à écrire à l'écran.
    pub fn recevoir(&mut self, v: Option<Vaisseau>, t: Instant) -> Vec<String> {
        let mut j = Vec::new();
        match (&self.v, &v) {
            (Some(a), Some(n)) if a.nom == n.nom => {
                if let (Some(x), Some(y)) = (a.coque, n.coque) {
                    if x - y > 0.0005 {
                        self.flash_coque = Some(t);
                        j.push(format!("Coque touchée : {:.1} %", y * 100.0));
                    }
                }
                if let (Some(x), Some(y)) = (a.boucliers, n.boucliers) {
                    let baisse = x.iter().zip(y).any(|(x, y)| x - y > 0.01);
                    // Couper les boucliers fait aussi baisser leur niveau : pas un impact.
                    if baisse && a.bouclier_allume && n.bouclier_allume && n.allume {
                        self.flash_bouclier = Some(t);
                        j.push(format!(
                            "Bouclier en baisse : avant {:.0}, arrière {:.0}, gauche {:.0}, droite {:.0} %",
                            y[0] * 100.0, y[1] * 100.0, y[2] * 100.0, y[3] * 100.0
                        ));
                    }
                }
                if n.impact && !a.impact {
                    self.flash_bouclier = Some(t);
                    j.push("Alerte impact".into());
                }
                if n.missile && !a.missile {
                    j.push("ALERTE MISSILE".into());
                }
            }
            (_, Some(n)) => {
                self.flash_coque = None;
                self.flash_bouclier = None;
                let c = n.coque.map_or("inconnue".into(), |c| format!("{:.0} %", c * 100.0));
                j.push(format!("À bord : {} (coque {c})", n.nom));
            }
            (Some(_), None) => j.push("Plus aux commandes d'un vaisseau".into()),
            _ => {}
        }
        self.v = v;
        j
    }

    pub fn image(&self, t: Instant, ms: u128) -> Image {
        let mut img = Image::new();
        let Some(v) = &self.v else {
            return tout([0, 10, 25]); // repos
        };
        if !v.allume {
            return tout([12, 12, 12]);
        }
        let phase = (ms / CLIGNO_MS) % 2 == 0;
        let recent = |d: Option<Instant>| d.is_some_and(|d| t.duration_since(d) < FLASH);

        let coque = match v.coque {
            Some(c) if c < 0.25 && !phase => [0; 3],
            Some(c) => couleur_coque(c),
            None => [40, 40, 40],
        };
        poser(&mut img, &LOGO, coque);
        poser(&mut img, &[0x00], coque);

        let b = v.boucliers;
        for (i, leds) in [&AVANT[..], &ARRIERE, &GAUCHE, &DROITE].into_iter().enumerate() {
            poser(&mut img, leds, b.map_or(coque, |b| couleur_bouclier(b[i])));
        }

        let mode = match VehicleMasterMode::try_from(v.mode) {
            Ok(VehicleMasterMode::Navigation) => [0, 40, 110],
            Ok(VehicleMasterMode::Scm) => [110, 45, 0],
            Ok(VehicleMasterMode::Stealth) => [60, 0, 90],
            _ => [30, 30, 30],
        };
        let boutons = match (v.missile, phase) {
            (true, true) => [255, 0, 160],
            (true, false) => [0; 3],
            _ => mode,
        };
        poser(&mut img, &BOUTONS, boutons);

        // L'impact passe devant l'anneau et les boutons.
        let flash = if recent(self.flash_coque) {
            Some([255, 0, 0])
        } else if recent(self.flash_bouclier) {
            Some([200, 230, 255])
        } else {
            None
        };
        if let Some(c) = flash {
            for z in [&AVANT[..], &ARRIERE, &GAUCHE, &DROITE] {
                poser(&mut img, z, c);
            }
            if !v.missile {
                poser(&mut img, &BOUTONS, c);
            }
        }
        img
    }
}

fn poser(img: &mut Image, leds: &[u8], c: Rgb) {
    for l in leds {
        img.insert(*l, c);
    }
}

pub fn tout(c: Rgb) -> Image {
    (0x00..=0x13).map(|l| (l, c)).collect()
}

/// Dégradé entre paliers, arrondi à 5 % près pour ne pas inonder le stick.
fn degrade(x: f32, paliers: &[(f32, Rgb)]) -> Rgb {
    let x = if x.is_finite() { (x.clamp(0.0, 1.0) * 20.0).round() / 20.0 } else { 0.0 };
    for w in paliers.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if x <= b {
            let k = ((x - a) / (b - a)).max(0.0);
            return std::array::from_fn(|i| {
                (ca[i] as f32 + (cb[i] as f32 - ca[i] as f32) * k).round() as u8
            });
        }
    }
    paliers[paliers.len() - 1].1
}

fn couleur_coque(x: f32) -> Rgb {
    degrade(x, &[(0.0, [255, 0, 0]), (0.3, [255, 20, 0]), (0.6, [255, 130, 0]), (1.0, [0, 220, 40])])
}

fn couleur_bouclier(x: f32) -> Rgb {
    degrade(x, &[(0.0, [0, 0, 0]), (0.05, [160, 0, 0]), (0.4, [255, 80, 0]), (0.7, [60, 80, 160]), (1.0, [0, 90, 255])])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(coque: f32, b: [f32; 4]) -> Option<Vaisseau> {
        Some(Vaisseau {
            nom: "Test".into(), coque: Some(coque), boucliers: Some(b),
            bouclier_allume: true, allume: true, mode: 2, ..Default::default()
        })
    }

    #[test]
    fn vingt_led_toujours() {
        let mut m = Moteur::default();
        let t = Instant::now();
        assert_eq!(m.image(t, 0).len(), 20);
        m.recevoir(v(1.0, [1.0; 4]), t);
        assert_eq!(m.image(t, 0).len(), 20);
    }

    #[test]
    fn coque_touchee_puis_retour() {
        let (mut m, t) = (Moteur::default(), Instant::now());
        m.recevoir(v(1.0, [1.0; 4]), t);
        assert_eq!(m.image(t, 0)[&0x04], [0, 90, 255]);
        assert_eq!(m.image(t, 0)[&0x01], [0, 220, 40]);
        m.recevoir(v(0.9, [1.0; 4]), t);
        assert_eq!(m.image(t, 0)[&0x04], [255, 0, 0]);
        assert_eq!(m.image(t + FLASH, 0)[&0x04], [0, 90, 255]);
    }

    #[test]
    fn une_seule_face() {
        let (mut m, t) = (Moteur::default(), Instant::now());
        m.recevoir(v(1.0, [0.0, 1.0, 1.0, 1.0]), t);
        let i = m.image(t, 0);
        assert_eq!(i[&0x04], [0, 0, 0]);
        assert_eq!(i[&0x0C], [0, 90, 255]);
    }

    #[test]
    fn couper_le_bouclier_nest_pas_un_impact() {
        let (mut m, t) = (Moteur::default(), Instant::now());
        m.recevoir(v(1.0, [1.0; 4]), t);
        let mut n = v(1.0, [0.0; 4]).unwrap();
        n.bouclier_allume = false;
        assert!(m.recevoir(Some(n), t).is_empty());
    }

    #[test]
    fn changer_de_vaisseau_nest_pas_un_degat() {
        let (mut m, t) = (Moteur::default(), Instant::now());
        m.recevoir(v(1.0, [1.0; 4]), t);
        let mut n = v(0.5, [0.2; 4]).unwrap();
        n.nom = "Autre".into();
        m.recevoir(Some(n), t);
        assert_ne!(m.image(t, 0)[&0x04], [255, 0, 0]);
    }

    #[test]
    fn missile_et_coque_critique_clignotent() {
        let (mut m, t) = (Moteur::default(), Instant::now());
        let mut n = v(0.1, [1.0; 4]).unwrap();
        n.missile = true;
        m.recevoir(Some(n), t);
        for led in [0x01, 0x10] {
            assert_ne!(m.image(t, 0)[&led], m.image(t, CLIGNO_MS)[&led]);
        }
    }
}
