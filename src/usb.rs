//! Écriture des LED des SOL-R par usbfs (interface 1, séparée du joystick).
//! Protocole : gort818/solr-led et Sammmy1036/SOL-R-LED-Studio.
use std::{
    collections::BTreeMap,
    fs,
    io,
    os::fd::AsRawFd,
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

pub type Rgb = [u8; 3];
pub type Image = BTreeMap<u8, Rgb>;

const INTERFACE: u32 = 1;
const EP_OUT: u32 = 0x02;
const EP_IN: u32 = 0x82;
const PAUSE: Duration = Duration::from_millis(15);

// _IOWR('U',2), _IOR('U',15), _IOR('U',21) de <linux/usbdevice_fs.h>
const USBDEVFS_BULK: libc::c_ulong = 0xC018_5502;
const USBDEVFS_CLAIMINTERFACE: libc::c_ulong = 0x8004_550F;
const USBDEVFS_CLEAR_HALT: libc::c_ulong = 0x8004_5515;

#[repr(C)]
struct Transfert {
    ep: u32,
    len: u32,
    timeout_ms: u32,
    data: *mut libc::c_void,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cote {
    Gauche,
    Droite,
}

impl Cote {
    pub fn nom(self) -> &'static str {
        match self {
            Cote::Gauche => "gauche",
            Cote::Droite => "droite",
        }
    }
    pub fn pid(self) -> &'static str {
        match self {
            Cote::Gauche => "042a",
            Cote::Droite => "0422",
        }
    }
}

fn lire(p: std::path::PathBuf) -> String {
    fs::read_to_string(p).unwrap_or_default().trim().to_owned()
}

pub fn chemin(cote: Cote) -> Option<String> {
    for e in fs::read_dir("/sys/bus/usb/devices").ok()?.flatten() {
        let p = e.path();
        if lire(p.join("idVendor")) == "044f" && lire(p.join("idProduct")) == cote.pid() {
            let bus: u32 = lire(p.join("busnum")).parse().ok()?;
            let dev: u32 = lire(p.join("devnum")).parse().ok()?;
            return Some(format!("/dev/bus/usb/{bus:03}/{dev:03}"));
        }
    }
    None
}

pub struct Stick {
    f: fs::File,
    vu: Image,
    age: BTreeMap<u8, u64>,
    tour: u64,
    pouce: bool,
}

impl Stick {
    pub fn ouvrir(cote: Cote) -> io::Result<Self> {
        let p = chemin(cote)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "stick non branché"))?;
        let f = fs::OpenOptions::new().read(true).write(true).open(p)?;
        let mut n = INTERFACE;
        // SAFETY: descripteur valide, argument = pointeur vers un u32 vivant.
        if unsafe { libc::ioctl(f.as_raw_fd(), USBDEVFS_CLAIMINTERFACE, &mut n) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { f, vu: Image::new(), age: BTreeMap::new(), tour: 0, pouce: false })
    }

    fn transfert(&self, ep: u32, buf: &mut [u8], timeout_ms: u32) -> io::Result<usize> {
        let mut t = Transfert {
            ep,
            len: buf.len() as u32,
            timeout_ms,
            data: buf.as_mut_ptr().cast(),
        };
        // SAFETY: `t` et `buf` vivent pendant tout l'appel, bloquant.
        let r = unsafe { libc::ioctl(self.f.as_raw_fd(), USBDEVFS_BULK, &mut t) };
        if r < 0 { Err(io::Error::last_os_error()) } else { Ok(r as usize) }
    }

    fn paquet(&self, p: &[u8]) -> io::Result<()> {
        let mut essai = 0;
        loop {
            let r = self.transfert(EP_OUT, &mut p.to_vec(), 500);
            // Vide les réponses du stick, sinon il finit par se bloquer.
            let mut b = [0u8; 64];
            for _ in 0..8 {
                if !matches!(self.transfert(EP_IN, &mut b, 5), Ok(n) if n > 0) {
                    break;
                }
            }
            match r {
                Ok(_) => return Ok(()),
                Err(e) if essai == 2 || e.raw_os_error() == Some(libc::ENODEV) => return Err(e),
                Err(e) => {
                    if e.raw_os_error() == Some(libc::EPIPE) {
                        let mut ep = EP_OUT;
                        // SAFETY: comme ci-dessus.
                        unsafe { libc::ioctl(self.f.as_raw_fd(), USBDEVFS_CLEAR_HALT, &mut ep) };
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
            essai += 1;
        }
    }

    pub fn afficher(&mut self, img: &Image) -> io::Result<()> {
        while self.avancer(img)? {}
        Ok(())
    }

    /// Envoie UN paquet utile, puis rend la main pour repartir de l'image la plus fraîche.
    /// Le pouce passe en premier (tirs), en alternance avec les LED les plus en retard.
    fn avancer(&mut self, img: &Image) -> io::Result<bool> {
        let mut diff: Vec<u8> =
            img.iter().filter(|(l, c)| self.vu.get(l) != Some(c)).map(|(l, _)| *l).collect();
        if diff.is_empty() {
            return Ok(false);
        }
        self.tour += 1;
        diff.sort_by_key(|l| self.age.get(l).copied().unwrap_or(0));
        let choix: Vec<u8> = if diff.contains(&0) && (!self.pouce || diff.len() == 1) {
            vec![0]
        } else {
            diff.into_iter().filter(|l| *l != 0).take(2).collect()
        };
        self.pouce = choix[0] == 0;
        let part: Image = choix.iter().map(|l| (*l, img[l])).collect();
        for p in paquets(&part) {
            self.paquet(&p)?;
        }
        for (l, c) in part {
            self.vu.insert(l, c);
            self.age.insert(l, self.tour);
        }
        thread::sleep(PAUSE);
        Ok(true)
    }
}

pub fn paquets(img: &Image) -> Vec<Vec<u8>> {
    let mut v = Vec::new();
    if let Some(c) = img.get(&0) {
        v.push([&[0x01, 0x88, 0x81, 0xFF, 0x00][..], c].concat());
    }
    let reste: Vec<_> = img.iter().filter(|(l, _)| **l != 0).collect();
    for deux in reste.chunks(2) {
        let (a, b) = (deux[0], deux[deux.len() - 1]); // toujours deux entrées par paquet
        v.push([&[0x01, 0x08, 0x85, 0xFF, *a.0][..], a.1, &[*b.0], b.1].concat());
    }
    v
}

/// Image voulue pour un stick, partagée avec son fil d'écriture.
#[derive(Default)]
pub struct Cible {
    img: Mutex<Image>,
    reveil: Condvar,
    pub erreur: Mutex<Option<String>>,
}

impl Cible {
    pub fn poser(&self, i: Image) {
        let mut g = self.img.lock().unwrap();
        if *g != i {
            *g = i;
            self.reveil.notify_one();
        }
    }
}

/// Un fil par stick : suit la cible, se rebranche tout seul.
pub fn boucle(cote: Cote, cible: Arc<Cible>) {
    let mut stick: Option<Stick> = None;
    loop {
        let img = cible.img.lock().unwrap().clone();
        let r = match stick.as_mut() {
            Some(s) => s.avancer(&img),
            None => Stick::ouvrir(cote).map(|s| {
                stick = Some(s);
                true
            }),
        };
        match r {
            Ok(true) => *cible.erreur.lock().unwrap() = None,
            Ok(false) => {
                let g = cible.img.lock().unwrap();
                if *g == img {
                    // Réveil périodique : détecte aussi un stick débranché.
                    let _ = cible.reveil.wait_timeout(g, Duration::from_secs(2));
                }
                if chemin(cote).is_none() {
                    stick = None;
                }
            }
            Err(e) => {
                stick = None;
                *cible.erreur.lock().unwrap() = Some(message(&e));
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
}

pub fn message(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(libc::EACCES) => "accès refusé, installe la règle udev (voir LISEZMOI.md)".into(),
        Some(libc::EBUSY) => "LED déjà utilisées par un autre programme".into(),
        _ => e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_des_paquets() {
        let i = Image::from([(0, [1, 2, 3]), (4, [4, 5, 6]), (5, [7, 8, 9]), (6, [10, 11, 12])]);
        assert_eq!(
            paquets(&i),
            vec![
                vec![0x01, 0x88, 0x81, 0xFF, 0, 1, 2, 3],
                vec![0x01, 0x08, 0x85, 0xFF, 4, 4, 5, 6, 5, 7, 8, 9],
                vec![0x01, 0x08, 0x85, 0xFF, 6, 10, 11, 12, 6, 10, 11, 12],
            ]
        );
    }

    #[test]
    fn taille_ioctl() {
        assert_eq!(std::mem::size_of::<Transfert>(), 24);
    }
}
