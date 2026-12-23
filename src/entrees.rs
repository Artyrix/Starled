//! Lecture des boutons des joysticks (evdev), en plus du jeu, sans les lui prendre.
use crate::usb::Cote;
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::Path,
    thread,
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;

pub type Bouton = (Cote, u16);

/// Numéro de bouton comme dans le jeu : 1 à 16, puis 17 et plus.
pub fn numero(code: u16) -> Option<u16> {
    match code {
        0x120..=0x12F => Some(code - 0x120 + 1),
        0x2C0..=0x2E7 => Some(code - 0x2C0 + 17),
        _ => None,
    }
}

pub fn led_du_bouton(n: u16) -> Option<u8> {
    Some(match n {
        5 => 0x11, 6 => 0x10, 7 => 0x12, 8 => 0x13,
        16 => 0x08, 17 => 0x07, 18 => 0x09, 19 => 0x0A,
        _ => return None,
    })
}

fn chemin(cote: Cote) -> Option<String> {
    for e in fs::read_dir("/sys/class/input").ok()?.flatten() {
        let n = e.file_name().into_string().ok()?;
        let l = |f: &str| fs::read_to_string(e.path().join("device/id").join(f)).unwrap_or_default();
        if n.starts_with("event") && l("vendor").trim() == "044f" && l("product").trim() == cote.pid() {
            return Some(format!("/dev/input/{n}"));
        }
    }
    None
}

pub fn boucle(cote: Cote, tx: UnboundedSender<(Bouton, bool)>) {
    loop {
        if let Some(mut f) = chemin(cote).and_then(|p| fs::File::open(p).ok()) {
            let mut b = [0u8; 24]; // struct input_event sur 64 bits
            while f.read_exact(&mut b).is_ok() {
                let (typ, code) =
                    (u16::from_ne_bytes([b[16], b[17]]), u16::from_ne_bytes([b[18], b[19]]));
                let v = i32::from_ne_bytes([b[20], b[21], b[22], b[23]]);
                if let (1, Some(n), 0 | 1) = (typ, numero(code), v) {
                    if tx.send(((cote, n), v == 1)).is_err() {
                        return;
                    }
                }
            }
        }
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
    for bal in xml.split('<') {
        if bal.starts_with("options ") {
            let p = attr(bal, "Product").unwrap_or_default().to_lowercase();
            let c = [Cote::Gauche, Cote::Droite].into_iter().find(|c| p.contains(&format!("{{{}044f", c.pid())));
            if let (Some(c), Some(i)) = (c, attr(bal, "instance")) {
                cotes.insert(i, c);
            }
        } else if bal.starts_with("action ") {
            action = attr(bal, "name").unwrap_or_default();
        } else if bal.starts_with("rebind ") && actions.contains(&action.as_str()) {
            let i = attr(bal, "input").unwrap_or_default();
            if let Some((js, b)) = i.strip_prefix("js").and_then(|r| r.split_once("_button")) {
                if let (Some(c), Ok(n)) = (cotes.get(js), b.trim().parse()) {
                    out.push((*c, n));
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

    #[test]
    fn numeros() {
        assert_eq!((numero(0x120), numero(0x12F), numero(0x2C0)), (Some(1), Some(16), Some(17)));
    }
}
