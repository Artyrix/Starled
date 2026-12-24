//! Linux : LED par usbfs, boutons par evdev.
use crate::{
    entrees::{chapeau, part, Geste, AXES},
    usb::Cote,
};
use std::{
    env, fs, io,
    io::Read,
    os::{fd::AsRawFd, unix::fs::OpenOptionsExt},
    path::{Path, PathBuf},
    process::Command,
};

const INTERFACE: u32 = 1;
const EP_OUT: u32 = 0x02;
const EP_IN: u32 = 0x82;

// _IOWR('U',2), _IOR('U',15), _IO('U',20), _IOR('U',21) de <linux/usbdevice_fs.h>
const USBDEVFS_BULK: libc::c_ulong = 0xC018_5502;
const USBDEVFS_CLAIMINTERFACE: libc::c_ulong = 0x8004_550F;
const USBDEVFS_RESET: libc::c_ulong = 0x5514;
const USBDEVFS_CLEAR_HALT: libc::c_ulong = 0x8004_5515;

/// LED des SOL-R ; palonniers Thrustmaster et joystick virtuel pour la bêta « joystick unique ».
const REGLE: &str = r#"SUBSYSTEM=="usb", ENV{DEVTYPE}=="usb_device", ATTR{idVendor}=="044f", ATTR{idProduct}=="0422|042a", TAG+="uaccess"
SUBSYSTEM=="input", KERNEL=="event*", ATTRS{idVendor}=="044f", TAG+="uaccess"
KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput""#;

#[repr(C)]
struct Transfert {
    ep: u32,
    len: u32,
    timeout_ms: u32,
    data: *mut libc::c_void,
}

fn lire(p: PathBuf) -> String {
    fs::read_to_string(p).unwrap_or_default().trim().to_owned()
}

/// Dossier du stick dans sysfs, comme « 5-1 », ou « 1-3.2 » derrière un hub.
fn sysfs(cote: Cote) -> Option<PathBuf> {
    fs::read_dir("/sys/bus/usb/devices").ok()?.flatten().map(|e| e.path()).find(|p| lire(p.join("idVendor")) == "044f" && lire(p.join("idProduct")) == cote.pid())
}

/// Le stick ne donne pas sa tension : on ne voit que les branchements qui ne peuvent pas lui
/// fournir ses 500 mA, et les surcharges que le port signale.
pub fn alimentation(cote: Cote) -> Option<&'static str> {
    let p = sysfs(cote)?;
    if lire(p.join("port/over_current_count")).parse::<u32>().is_ok_and(|n| n > 0) {
        return Some("le port USB a signalé une surcharge");
    }
    let hub = p.with_file_name(p.file_name()?.to_str()?.rsplit_once('.')?.0);
    hub_sans_courant(&lire(hub.join("bmAttributes"))).then_some("branché sur un hub sans alimentation")
}

/// Bit 6 de bmAttributes : le hub a sa propre alimentation.
fn hub_sans_courant(attributs: &str) -> bool {
    u8::from_str_radix(attributs, 16).is_ok_and(|a| a & 0x40 == 0)
}

fn chemin(cote: Cote) -> Option<String> {
    let p = sysfs(cote)?;
    let n = |f| lire(p.join(f)).parse::<u32>().ok();
    Some(format!("/dev/bus/usb/{:03}/{:03}", n("busnum")?, n("devnum")?))
}

pub fn branche(cote: Cote) -> bool {
    chemin(cote).is_some()
}

/// L'interface des LED d'un stick, ouverte.
pub struct Port(fs::File);

impl Port {
    pub fn ouvrir(cote: Cote) -> io::Result<Self> {
        let p = chemin(cote).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "stick non branché"))?;
        let f = fs::OpenOptions::new().read(true).write(true).open(p)?;
        let mut n = INTERFACE;
        // SAFETY: descripteur valide, argument = pointeur vers un u32 vivant.
        if unsafe { libc::ioctl(f.as_raw_fd(), USBDEVFS_CLAIMINTERFACE, &mut n) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(f))
    }

    fn transfert(&self, ep: u32, buf: &mut [u8], timeout_ms: u32) -> io::Result<usize> {
        let mut t = Transfert { ep, len: buf.len() as u32, timeout_ms, data: buf.as_mut_ptr().cast() };
        // SAFETY: `t` et `buf` vivent pendant tout l'appel, bloquant.
        let r = unsafe { libc::ioctl(self.0.as_raw_fd(), USBDEVFS_BULK, &mut t) };
        if r < 0 { Err(io::Error::last_os_error()) } else { Ok(r as usize) }
    }

    pub fn ecrire(&self, p: &[u8]) -> io::Result<()> {
        self.transfert(EP_OUT, &mut p.to_vec(), 500).map(|_| ())
    }

    /// Bloqué, le stick attend qu'on lise ses erreurs ; il repart une fois ses deux canaux remis à zéro.
    pub fn debloquer(&self) {
        let mut b = [0u8; 64];
        for _ in 0..16 {
            if !matches!(self.transfert(EP_IN, &mut b, 20), Ok(n) if n > 0) {
                break;
            }
        }
        for mut ep in [EP_OUT, EP_IN] {
            // SAFETY: descripteur valide, argument = pointeur vers un u32 vivant.
            unsafe { libc::ioctl(self.0.as_raw_fd(), USBDEVFS_CLEAR_HALT, &mut ep) };
        }
    }

    pub fn parti(e: &io::Error) -> bool {
        e.raw_os_error() == Some(libc::ENODEV)
    }

    /// Redémarre le stick par l'USB, comme un débranchement très court.
    pub fn redemarrer(self) -> io::Result<()> {
        // SAFETY: descripteur valide, cet appel n'a pas d'argument.
        if unsafe { libc::ioctl(self.0.as_raw_fd(), USBDEVFS_RESET) } < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}

/// Numéro de bouton comme dans le jeu : 1 à 16, puis 17 et plus.
fn numero(code: u16) -> Option<u16> {
    match code {
        0x120..=0x12F => Some(code - 0x120 + 1),
        0x2C0..=0x2E7 => Some(code - 0x2C0 + 17),
        _ => None,
    }
}

/// Lit un stick jusqu'à ce qu'il parte, ou que `f` rende faux.
pub fn gestes(cote: Cote, f: &mut dyn FnMut(Geste) -> bool) -> bool {
    let chemin = || {
        for e in fs::read_dir("/sys/class/input").ok()?.flatten() {
            let n = e.file_name().into_string().ok()?;
            let l = |f: &str| lire(e.path().join("device/id").join(f));
            if n.starts_with("event") && l("vendor") == "044f" && l("product") == cote.pid() {
                return Some(format!("/dev/input/{n}"));
            }
        }
        None
    };
    let Some(mut s) = chemin().and_then(|p| fs::File::open(p).ok()) else { return true };
    let mut bornes = [(0i64, 65_535i64); AXES];
    let mut avant = [-1.0f32; AXES];
    // Le système n'annonce que les changements : on demande d'abord où en est chaque commande.
    let mut b = [0u8; 96];
    // SAFETY: EVIOCGKEY(96), tampon de cette taille.
    if unsafe { libc::ioctl(s.as_raw_fd(), 0x8060_4518, b.as_mut_ptr()) } >= 0 {
        let tenus = (0..768u16).filter(|c| b[(c / 8) as usize] >> (c % 8) & 1 == 1).filter_map(numero);
        if !tenus.collect::<Vec<_>>().into_iter().all(|n| f(Geste::Deja(n))) {
            return false;
        }
    }
    for a in 0..AXES {
        let mut i = [0i32; 6];
        // SAFETY: EVIOCGABS(a), struct input_absinfo = six entiers.
        if unsafe { libc::ioctl(s.as_raw_fd(), 0x8018_4540 + a as libc::c_ulong, i.as_mut_ptr()) } >= 0 && i[2] > i[1] {
            bornes[a] = (i[1].into(), i[2].into());
            avant[a] = part(i[0].into(), bornes[a].0, bornes[a].1);
            if !f(Geste::Axe(a as u8, avant[a])) {
                return false;
            }
        }
    }
    let mut b = [0u8; 24]; // struct input_event sur 64 bits
    while s.read_exact(&mut b).is_ok() {
        let (typ, code) = (u16::from_ne_bytes([b[16], b[17]]), u16::from_ne_bytes([b[18], b[19]]));
        let v = i32::from_ne_bytes([b[20], b[21], b[22], b[23]]);
        let suite = match (typ, code) {
            (1, _) if v < 2 => numero(code).is_none_or(|n| f(Geste::Bouton(n, v == 1))),
            (3, 0..=7) => {
                let a = code as usize;
                let p = part(v.into(), bornes[a].0, bornes[a].1);
                std::mem::replace(&mut avant[a], p) == p || f(Geste::Axe(a as u8, p))
            }
            (3, 0x10 | 0x11) => chapeau(code == 0x11, v).into_iter().all(&mut *f),
            _ => true,
        };
        if !suite {
            return false;
        }
    }
    f(Geste::Parti)
}

pub fn dossier() -> PathBuf {
    if let Some(d) = env::var_os("STARLED_DOSSIER") {
        return d.into();
    }
    PathBuf::from(env::var("HOME").unwrap_or_default()).join(".config/starled")
}

/// Dossiers où le jeu s'installe d'habitude, sous Wine.
pub fn jeux() -> Vec<PathBuf> {
    let ici = PathBuf::from(env::var("HOME").unwrap_or_default());
    ["Games/star-citizen", "Jeux/StarCitizen/star-citizen", "Jeux/star-citizen", ".wine", "star-citizen"]
        .iter()
        .map(|p| ici.join(p).join("drive_c/Program Files/Roberts Space Industries/StarCitizen/LIVE"))
        .collect()
}

/// Star Citizen tourne-t-il ?
pub fn jeu_lance() -> bool {
    fs::read_dir("/proc").is_ok_and(|d| {
        d.flatten().any(|e| fs::read(e.path().join("cmdline")).is_ok_and(|c| c.split(|b| *b == 0).next().is_some_and(|a| a.ends_with(b"StarCitizen.exe"))))
    })
}

/// Fichier neuf, lisible par l'utilisateur seulement.
pub fn fichier_prive(p: &Path) -> io::Result<fs::File> {
    fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(p)
}

pub fn ouvreur(url: &str) -> Command {
    let mut c = Command::new("xdg-open");
    c.arg(url);
    c
}

/// Ouvre l'accès aux LED : règle udev, le système demande le mot de passe.
pub fn autoriser() -> Result<(), String> {
    let s = r#"printf '%s\n' "$1" > /etc/udev/rules.d/70-solr-led.rules && udevadm control --reload && udevadm trigger --subsystem-match=usb --subsystem-match=input --subsystem-match=misc && udevadm settle -t 5"#;
    match Command::new("pkexec").args(["/bin/sh", "-c", s, "sh", REGLE]).status() {
        Ok(s) if s.success() => Ok(()),
        Ok(_) => Err("autorisation refusée".into()),
        Err(e) => Err(format!("pkexec : {e}")),
    }
}

pub fn commande_admin(_: &str) -> Option<Result<(), String>> {
    None
}

/// Après le redémarrage des sticks, rien d'autre à défaire : la règle udev n'ouvre qu'un accès.
pub fn defaire() -> Result<(), String> {
    Ok(())
}

pub async fn attendre_arret() {
    use tokio::signal::unix::{signal, SignalKind};
    let (Ok(mut a), Ok(mut b)) = (signal(SignalKind::interrupt()), signal(SignalKind::terminate())) else {
        return std::future::pending().await;
    };
    tokio::select! { _ = a.recv() => {}, _ = b.recv() => {} }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taille_ioctl() {
        assert_eq!(std::mem::size_of::<Transfert>(), 24);
    }

    #[test]
    fn hubs() {
        assert!(hub_sans_courant("a0") && hub_sans_courant("80"));
        assert!(!hub_sans_courant("e0") && !hub_sans_courant("c0") && !hub_sans_courant(""));
    }

    #[test]
    fn numeros() {
        assert_eq!((numero(0x120), numero(0x12F), numero(0x2C0)), (Some(1), Some(16), Some(17)));
    }
}
