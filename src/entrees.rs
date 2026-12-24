//! Lecture des joysticks (boutons, chapeau, axes), en plus du jeu, sans les lui prendre.
use crate::{systeme, usb::Cote};
use std::{
    collections::HashMap,
    fs,
    path::Path,
    thread,
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;

pub type Bouton = (Cote, u16);

/// Le chapeau compte comme quatre boutons, après tous les vrais : haut, droite, bas, gauche.
pub const CHAPEAU: u16 = 101;
/// Le sélecteur de la base garde toujours un de ces boutons enfoncé.
pub const CRANS: std::ops::RangeInclusive<u16> = 20..=23;
/// Axes d'une base, dans l'ordre du système : X, Y, Z, rotations X, Y, Z, curseurs 1 et 2.
pub const AXES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Geste {
    Bouton(u16, bool),
    /// Déjà enfoncé quand on a ouvert le joystick : ce n'est pas un appui.
    Deja(u16),
    /// Position de 0 à 1.
    Axe(u8, f32),
    /// Joystick débranché : plus rien n'est tenu.
    Parti,
}

/// Position arrondie au millième : au repos, un axe tremble un peu.
pub fn part(v: i64, min: i64, max: i64) -> f32 {
    let p = (v - min) as f64 / (max - min).max(1) as f64;
    ((p.clamp(0.0, 1.0) * 1000.0).round() / 1000.0) as f32
}

/// Un des deux axes du chapeau (-1, 0, 1) : ses deux boutons.
pub fn chapeau(vertical: bool, v: i32) -> [Geste; 2] {
    let (moins, plus) = if vertical { (CHAPEAU, CHAPEAU + 2) } else { (CHAPEAU + 3, CHAPEAU + 1) };
    [Geste::Bouton(moins, v < 0), Geste::Bouton(plus, v > 0)]
}

pub fn led_du_bouton(n: u16) -> Option<u8> {
    Some(match n {
        5 => 0x11, 6 => 0x10, 7 => 0x12, 8 => 0x13,
        16 => 0x08, 17 => 0x07, 18 => 0x09, 19 => 0x0A,
        _ => return None,
    })
}

pub fn boucle(cote: Cote, tx: UnboundedSender<(Cote, Geste)>) {
    while systeme::gestes(cote, &mut |g| tx.send((cote, g)).is_ok()) {
        thread::sleep(Duration::from_secs(2));
    }
}

/// Boutons affectés à des actions dans le profil du jeu (actionmaps.xml).
pub fn profil(jeu: &Path, actions: &[&str]) -> Vec<Bouton> {
    let t = fs::read_to_string(jeu.join("user/client/0/Profiles/default/actionmaps.xml"))
        .unwrap_or_default();
    boutons_du_profil(&t, actions)
}

pub fn boutons_du_profil(xml: &str, actions: &[&str]) -> Vec<Bouton> {
    let attr = |s: &str, n: &str| -> Option<String> {
        let d = s.split_once(&format!("{n}=\""))?.1;
        Some(d.split_once('"')?.0.to_owned())
    };
    let (mut cotes, mut out, mut action) = (HashMap::new(), Vec::new(), String::new());
    let virtuel = format!("{{{:04x}{:04x}", crate::virtuel::PRODUIT, crate::virtuel::VENDEUR);
    let mut unique = None;
    for bal in xml.split('<') {
        if bal.starts_with("options ") {
            let p = attr(bal, "Product").unwrap_or_default().to_lowercase();
            let c = [Cote::Gauche, Cote::Droite].into_iter().find(|c| p.contains(&format!("{{{}044f", c.pid())));
            if p.contains(&virtuel) {
                unique = attr(bal, "instance").map(|i| (i, crate::virtuel::Reglage::charger()));
            } else if let (Some(c), Some(i)) = (c, attr(bal, "instance")) {
                cotes.insert(i, c);
            }
        } else if bal.starts_with("action ") {
            action = attr(bal, "name").unwrap_or_default();
        } else if bal.starts_with("rebind ") && actions.contains(&action.as_str()) {
            let i = attr(bal, "input").unwrap_or_default();
            if let Some((js, b)) = i.strip_prefix("js").and_then(|r| r.split_once("_button")) {
                if let (Some(c), Ok(n)) = (cotes.get(js), b.trim().parse()) {
                    out.push((*c, n));
                } else if let (Some((i, r)), Ok(n)) = (&unique, b.trim().parse()) {
                    out.extend(r.origine(n).filter(|_| i == js));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_et_chapeau() {
        assert_eq!([0, 32_768, 65_535, 70_000].map(|v| part(v, 0, 65_535)), [0.0, 0.5, 1.0, 1.0]);
        assert_eq!(chapeau(true, -1), [Geste::Bouton(CHAPEAU, true), Geste::Bouton(CHAPEAU + 2, false)]);
        assert_eq!(chapeau(false, 1), [Geste::Bouton(CHAPEAU + 3, false), Geste::Bouton(CHAPEAU + 1, true)]);
    }

    #[test]
    fn lit_le_profil() {
        let x = r#"<options type="joystick" instance="3" Product="Base  {042A044F-0000}"/>
            <action name="v_attack1"><rebind input="js3_button24"/></action>
            <action name="autre"><rebind input="js3_button2"/></action>"#;
        assert_eq!(boutons_du_profil(x, &["v_attack1"]), [(Cote::Gauche, 24)]);
    }
}
