//! Joystick virtuel sous Linux : lecture evdev avec capture exclusive, écriture par uinput.
use crate::{
    entrees::{chapeau, Geste},
    usb::Cote,
    virtuel::{Appareil, Etat, AXES, BOUTONS, CHAPEAUX, NOM, PRODUIT, VENDEUR},
};
use std::{
    collections::BTreeMap,
    fs, io,
    io::{Read, Write},
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::PathBuf,
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::UnboundedSender;

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;
const HAT: u16 = 0x10;
const MAX: i32 = 65535;

const EVIOCGRAB: libc::c_ulong = 0x4004_4590;
const UI_DEV_CREATE: libc::c_ulong = 0x5501;
const UI_DEV_SETUP: libc::c_ulong = 0x405C_5503;
const UI_ABS_SETUP: libc::c_ulong = 0x401C_5504;
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;

const fn evioc(n: u32, taille: usize) -> libc::c_ulong {
    ((2u32 << 30) | ((taille as u32) << 16) | (0x45 << 8) | n) as libc::c_ulong
}

/// Code du bouton virtuel `n` (dès 1), dans l'ordre où SDL les numérote. On évite les codes de
/// manette (0x130 et suivants) : le jeu la prendrait pour une manette Xbox.
fn code(n: u16) -> u16 {
    match n {
        1..=16 => 0x120 + n - 1,
        17..=80 => 0x2C0 + n - 17,
        _ => 0x100 + n - 81,
    }
}

fn evenement(typ: u16, code: u16, v: i32) -> [u8; 24] {
    let mut b = [0; 24];
    b[16..18].copy_from_slice(&typ.to_ne_bytes());
    b[18..20].copy_from_slice(&code.to_ne_bytes());
    b[20..24].copy_from_slice(&v.to_ne_bytes());
    b
}

struct Virtuel {
    f: fs::File,
    vu: BTreeMap<(u16, u16), i32>,
}

impl Virtuel {
    fn creer() -> io::Result<Self> {
        let f = fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open("/dev/uinput")?;
        let fd = f.as_raw_fd();
        let ok = |r: libc::c_int| if r < 0 { Err(io::Error::last_os_error()) } else { Ok(()) };
        // SAFETY: descripteur valide ; tampons aux tailles inscrites dans les numéros d'ioctl.
        unsafe {
            ok(libc::ioctl(fd, UI_SET_EVBIT, EV_KEY as libc::c_int))?;
            ok(libc::ioctl(fd, UI_SET_EVBIT, EV_ABS as libc::c_int))?;
            for n in 1..=BOUTONS {
                ok(libc::ioctl(fd, UI_SET_KEYBIT, code(n) as libc::c_int))?;
            }
            // struct uinput_abs_setup : code, puis input_absinfo (valeur, min, max, fuzz, flat, résolution)
            let axes = (0..AXES as u16).map(|a| (a, MAX / 2, 0, MAX)).chain((0..CHAPEAUX as u16 * 2).map(|h| (HAT + h, 0, -1, 1)));
            for (a, v, min, max) in axes {
                let mut s = [0u8; 28];
                s[..2].copy_from_slice(&a.to_ne_bytes());
                for (i, x) in [v, min, max].iter().enumerate() {
                    s[4 + i * 4..8 + i * 4].copy_from_slice(&x.to_ne_bytes());
                }
                ok(libc::ioctl(fd, UI_ABS_SETUP, s.as_ptr()))?;
            }
            // struct uinput_setup : input_id (bus, vendeur, produit, version), nom, effets
            let mut s = [0u8; 92];
            for (i, x) in [0x03u16, VENDEUR, PRODUIT, 1].iter().enumerate() {
                s[i * 2..i * 2 + 2].copy_from_slice(&x.to_ne_bytes());
            }
            s[8..8 + NOM.len()].copy_from_slice(NOM.as_bytes());
            ok(libc::ioctl(fd, UI_DEV_SETUP, s.as_ptr()))?;
            ok(libc::ioctl(fd, UI_DEV_CREATE))?;
        }
        Ok(Self { f, vu: BTreeMap::new() })
    }

    fn mettre(&mut self, typ: u16, code: u16, v: i32) -> io::Result<()> {
        if self.vu.insert((typ, code), v) != Some(v) {
            self.f.write_all(&evenement(typ, code, v))?;
        }
        Ok(())
    }

    fn fin_trame(&mut self) -> io::Result<()> {
        self.f.write_all(&evenement(EV_SYN, 0, 0))
    }
}

struct Vrai {
    f: fs::File,
    chemin: PathBuf,
    a: Appareil,
    /// Codes des boutons, dans l'ordre de leurs numéros.
    codes: Vec<u16>,
    bornes: BTreeMap<u16, (i32, i32)>,
    capture: bool,
}

impl Vrai {
    fn capturer(&mut self, oui: bool) -> bool {
        // SAFETY: descripteur valide, argument entier.
        let r = unsafe { libc::ioctl(self.f.as_raw_fd(), EVIOCGRAB, oui as libc::c_int) };
        self.capture = oui && r == 0;
        r == 0
    }

    fn axe(&self, code: u16) -> Option<i32> {
        let mut b = [0i32; 6];
        // SAFETY: struct input_absinfo = six entiers.
        (unsafe { libc::ioctl(self.f.as_raw_fd(), evioc(0x40 + code as u32, 24), b.as_mut_ptr()) } >= 0).then_some(b[0])
    }

    fn part(&self, code: u16, v: i32) -> f32 {
        let (min, max) = self.bornes.get(&code).copied().unwrap_or((0, MAX));
        ((v - min) as f32 / (max - min).max(1) as f32).clamp(0.0, 1.0)
    }

    fn cote(&self) -> Option<Cote> {
        [Cote::Gauche, Cote::Droite].into_iter().find(|c| self.a.cle == format!("044f:{}", c.pid()))
    }
}

fn bits(f: &fs::File, typ: u16) -> Vec<u16> {
    let mut b = [0u8; 96];
    // SAFETY: tampon de la taille annoncée.
    if unsafe { libc::ioctl(f.as_raw_fd(), evioc(0x20 + typ as u32, b.len()), b.as_mut_ptr()) } < 0 {
        return Vec::new();
    }
    (0..768).filter(|i| b[(i / 8) as usize] >> (i % 8) & 1 == 1).collect()
}

/// Joysticks et palonniers branchés, lisibles ou non : (chemin, clé, nom).
fn liste() -> Vec<(PathBuf, String, String)> {
    let mut v = Vec::new();
    for e in fs::read_dir("/sys/class/input").into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let l = |f: &str| fs::read_to_string(e.path().join("device").join(f)).unwrap_or_default().trim().to_owned();
        if !n.starts_with("event") {
            continue;
        }
        let (vid, pid) = (l("id/vendor"), l("id/product"));
        if vid == format!("{VENDEUR:04x}") || l("capabilities/abs") == "0" {
            continue;
        }
        // Mots de 64 bits, le plus fort d'abord : 0x120 est au mot 4, 0x2C0 au mot 11.
        let touches: Vec<u64> = l("capabilities/key").split_whitespace().rev().map(|m| u64::from_str_radix(m, 16).unwrap_or(0)).collect();
        let mot = |i: usize| touches.get(i).copied().unwrap_or(0);
        let (joystick, manette) = (mot(4) >> 32 & 0xFFFF != 0 || mot(11) != 0, mot(4) >> 48 != 0);
        // Un palonnier n'a pas de bouton : reconnu par son fabricant (Thrustmaster) et l'absence de touches.
        if (joystick && !manette) || (vid == "044f" && touches.iter().all(|m| *m == 0)) {
            v.push((n.trim_start_matches("event").parse::<u32>().unwrap_or(0), PathBuf::from("/dev/input").join(&n), format!("{vid}:{pid}"), l("name")));
        }
    }
    v.sort();
    let mut vus: BTreeMap<String, u32> = BTreeMap::new();
    let mut l: Vec<_> = v
        .into_iter()
        .map(|(_, p, cle, nom)| {
            let k = vus.entry(cle.clone()).or_default();
            *k += 1;
            // Deux modèles identiques : départagés par leur ordre.
            (p, if *k > 1 { format!("{cle}#{k}") } else { cle }, nom)
        })
        .collect();
    // Les SOL-R d'abord, gauche puis droite : la numérotation de départ est la même pour tous.
    l.sort_by_key(|(_, c, _)| (!c.starts_with("044f:042a"), !c.starts_with("044f:0422")));
    l
}

fn ouvrir(p: PathBuf, cle: String, nom: String) -> io::Result<Vrai> {
    let f = fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(&p)?;
    let mut codes: Vec<u16> = bits(&f, EV_KEY).into_iter().filter(|c| *c >= 0x100).collect();
    codes.sort_by_key(|c| (*c < 0x120, *c));
    let abs = bits(&f, EV_ABS);
    let axes: Vec<u16> = abs.iter().copied().filter(|a| *a < HAT).collect();
    let chapeaux = abs.iter().filter(|a| (HAT..HAT + 8).contains(*a)).count() as u8 / 2;
    let bornes = axes
        .iter()
        .filter_map(|a| {
            let mut b = [0i32; 6];
            // SAFETY: struct input_absinfo = six entiers.
            (unsafe { libc::ioctl(f.as_raw_fd(), evioc(0x40 + *a as u32, 24), b.as_mut_ptr()) } >= 0).then_some((*a, (b[1], b[2])))
        })
        .collect();
    let a = Appareil { cle, nom, boutons: codes.len() as u16, chapeaux, axes };
    Ok(Vrai { f, chemin: p, a, codes, bornes, capture: false })
}

pub fn boucle_virtuelle(etat: &Mutex<Etat>, tx: UnboundedSender<(Cote, Geste)>) {
    let mut vrais: Vec<Vrai> = Vec::new();
    let mut virt: Option<Virtuel> = None;
    let mut cherche: Option<Instant> = None;
    loop {
        let (actif, regarde) = {
            let e = etat.lock().unwrap();
            (e.reglage.actif, e.regarde())
        };
        if !actif && !regarde {
            // Fermer les fichiers rend les joysticks, et retire le virtuel.
            vrais.clear();
            virt = None;
            cherche = None;
            let mut e = etat.lock().unwrap();
            e.axes.clear();
            e.en_marche = false;
            drop(e);
            thread::sleep(Duration::from_millis(300));
            continue;
        }
        if cherche.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            cherche = Some(Instant::now());
            if !actif {
                virt = None;
            } else if virt.is_none() {
                match Virtuel::creer() {
                    Ok(v) => virt = Some(v),
                    Err(e) => etat.lock().unwrap().erreur = if e.kind() == io::ErrorKind::PermissionDenied { "à autoriser une fois".into() } else { e.to_string() },
                }
            }
            let mut interdits = Vec::new();
            for (p, cle, nom) in liste() {
                if vrais.iter().any(|v| v.chemin == p) {
                    continue;
                }
                match ouvrir(p, cle, nom.clone()) {
                    Ok(v) => {
                        let mut e = etat.lock().unwrap();
                        if e.reglage.decouvrir(v.a.clone()) {
                            if let Err(x) = e.reglage.enregistrer() {
                                e.erreur = x.to_string();
                            }
                        }
                        let axes = v.a.axes.iter().filter_map(|a| Some((*a, v.part(*a, v.axe(*a)?)))).collect();
                        e.axes.insert(v.a.cle.clone(), axes);
                        drop(e);
                        vrais.push(v);
                    }
                    Err(e) if e.kind() == io::ErrorKind::PermissionDenied => interdits.push(nom),
                    Err(_) => {}
                }
            }
            // Jamais de capture sans joystick virtuel : le jeu n'aurait plus rien.
            let marche = virt.is_some();
            let mut refus = None;
            for v in vrais.iter_mut().filter(|v| v.capture != marche) {
                if !v.capturer(marche) && marche {
                    refus = Some(format!("{} est déjà pris par un autre programme", v.a.nom));
                }
            }
            let mut e = etat.lock().unwrap();
            e.interdits = interdits;
            e.en_marche = marche;
            if marche || !actif {
                e.erreur = refus.unwrap_or_default();
            }
        }

        let mut fds: Vec<libc::pollfd> = vrais.iter().map(|v| libc::pollfd { fd: v.f.as_raw_fd(), events: libc::POLLIN, revents: 0 }).collect();
        // SAFETY: tableau vivant, de la longueur donnée.
        unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 200) };
        let mut partis = Vec::new();
        let mut change = Vec::new();
        for (i, p) in fds.iter().enumerate().filter(|(_, p)| p.revents != 0) {
            let mut b = [0u8; 24 * 64];
            match vrais[i].f.read(&mut b) {
                Ok(n) if n > 0 => {
                    for k in b[..n].chunks_exact(24) {
                        let (typ, code) = (u16::from_ne_bytes([k[16], k[17]]), u16::from_ne_bytes([k[18], k[19]]));
                        change.push((i, typ, code, i32::from_ne_bytes([k[20], k[21], k[22], k[23]])));
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                _ => partis.push(i),
            }
            if p.revents & (libc::POLLHUP | libc::POLLERR) != 0 && !partis.contains(&i) {
                partis.push(i);
            }
        }
        let mut e = etat.lock().unwrap();
        let mut r = Ok(());
        for (i, typ, code_, v) in change {
            let s = &vrais[i];
            match typ {
                EV_ABS if code_ < HAT => {
                    let p = s.part(code_, v);
                    e.axes.entry(s.a.cle.clone()).or_default().insert(code_, p);
                    // Capturé, le joystick ne parle plus qu'à nous : les effets passent par ici.
                    if let Some(c) = s.cote().filter(|_| s.capture && (code_ as usize) < AXES) {
                        let _ = tx.send((c, Geste::Axe(code_ as u8, (p * 1000.0).round() / 1000.0)));
                    }
                }
                EV_ABS if code_ < HAT + 8 => {
                    if let Some(c) = s.cote().filter(|_| s.capture && code_ < HAT + 2) {
                        for g in chapeau(code_ == HAT + 1, v) {
                            let _ = tx.send((c, g));
                        }
                    }
                    if let (Some(d), Some((_, h))) = (virt.as_mut(), e.reglage.base(&s.a.cle)) {
                        let c = code_ + h as u16 * 2;
                        if c < HAT + CHAPEAUX as u16 * 2 {
                            r = r.and(d.mettre(EV_ABS, c, v.signum()));
                        }
                    }
                }
                EV_KEY if v < 2 => {
                    let Some(n) = s.codes.iter().position(|c| *c == code_).map(|n| n as u16 + 1) else { continue };
                    if let (Some(d), Some(b)) = (virt.as_mut(), e.reglage.bouton(&s.a.cle, n)) {
                        r = r.and(d.mettre(EV_KEY, code(b), v));
                    }
                    if let Some(c) = s.cote().filter(|_| s.capture) {
                        let _ = tx.send((c, Geste::Bouton(n, v == 1)));
                    }
                }
                _ => {}
            }
        }
        partis.sort();
        for i in partis.into_iter().rev() {
            let s = vrais.remove(i);
            e.axes.remove(&s.a.cle);
            // Débranché : tout est relâché, les axes reviennent au centre.
            if let Some(d) = virt.as_mut() {
                for n in 1..=s.a.boutons {
                    if let Some(b) = e.reglage.bouton(&s.a.cle, n) {
                        r = r.and(d.mettre(EV_KEY, code(b), 0));
                    }
                }
                if let Some((_, h)) = e.reglage.base(&s.a.cle) {
                    for c in (h..h + s.a.chapeaux).filter(|c| *c < CHAPEAUX) {
                        r = r.and(d.mettre(EV_ABS, HAT + c as u16 * 2, 0)).and(d.mettre(EV_ABS, HAT + c as u16 * 2 + 1, 0));
                    }
                }
            }
            if let Some(c) = s.cote().filter(|_| s.capture) {
                let _ = tx.send((c, Geste::Parti));
            }
        }
        if let Some(d) = virt.as_mut() {
            for (a, v) in e.reglage.sortie(&e.axes).into_iter().enumerate() {
                r = r.and(d.mettre(EV_ABS, a as u16, (v * MAX as f32).round() as i32));
            }
            if r.and(d.fin_trame()).is_err() {
                virt = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_uniques_et_pas_de_manette() {
        let l: std::collections::BTreeSet<u16> = (1..=BOUTONS).map(code).collect();
        assert_eq!(l.len(), BOUTONS as usize);
        assert!(l.iter().all(|c| !(0x110..0x120).contains(c) && !(0x130..0x2C0).contains(c) && *c <= 0x2FF));
    }

    #[test]
    fn numeros_d_ioctl() {
        assert_eq!((evioc(0x40, 24), evioc(0x21, 96)), (0x8018_4540, 0x8060_4521));
    }

    /// Vrai périphérique : `cargo test --lib joystick_virtuel -- --ignored`, jeu fermé.
    #[test]
    #[ignore]
    fn joystick_virtuel() {
        let mut v = Virtuel::creer().unwrap();
        thread::sleep(Duration::from_millis(800));
        let p = fs::read_dir("/sys/class/input")
            .unwrap()
            .flatten()
            .find(|e| e.file_name().to_string_lossy().starts_with("event") && fs::read_to_string(e.path().join("device/name")).is_ok_and(|n| n.trim() == NOM))
            .unwrap();
        let mut f = fs::File::open(PathBuf::from("/dev/input").join(p.file_name())).unwrap();
        assert_eq!((bits(&f, EV_KEY).len(), bits(&f, EV_ABS).len()), (90, 16));
        v.mettre(EV_KEY, code(88), 1).unwrap();
        v.mettre(EV_ABS, 0, 1000).unwrap();
        v.fin_trame().unwrap();
        let mut b = [0u8; 24 * 3];
        f.read_exact(&mut b).unwrap();
        assert_eq!((&b[16..24], &b[40..48]), (&evenement(EV_KEY, code(88), 1)[16..], &evenement(EV_ABS, 0, 1000)[16..]));
    }
}
