//! Lecture des boutons des joysticks, en plus du jeu, sans les lui prendre.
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

pub fn led_du_bouton(n: u16) -> Option<u8> {
    Some(match n {
        5 => 0x11, 6 => 0x10, 7 => 0x12, 8 => 0x13,
        16 => 0x08, 17 => 0x07, 18 => 0x09, 19 => 0x0A,
        _ => return None,
    })
}

pub fn boucle(cote: Cote, tx: UnboundedSender<(Bouton, bool)>) {
    while systeme::boutons(cote, &mut |n, appuye| tx.send(((cote, n), appuye)).is_ok()) {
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
    fn lit_le_profil() {
        let x = r#"<options type="joystick" instance="3" Product="Base  {042A044F-0000}"/>
            <action name="v_attack1"><rebind input="js3_button24"/></action>
            <action name="autre"><rebind input="js3_button2"/></action>"#;
        assert_eq!(boutons_du_profil(x, &["v_attack1"]), [(Cote::Gauche, 24)]);
    }
}
