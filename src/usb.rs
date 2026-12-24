//! Écriture des LED des SOL-R (interface 1, séparée du joystick).
//! Protocole : gort818/solr-led et Sammmy1036/SOL-R-LED-Studio, plus nos mesures (paquets de 15 LED).
use crate::systeme::{alimentation, branche, Port};
use std::{
    collections::BTreeMap,
    io,
    sync::{atomic::{AtomicBool, Ordering}, Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

pub type Rgb = [u8; 3];
pub type Image = BTreeMap<u8, Rgb>;

/// Temps entre deux paquets d'un stick. Mesuré : sous 10 ms environ, il se bloque.
const PAUSE: Duration = Duration::from_millis(12);
/// LED par paquet : 64 octets au plus, dont 4 d'en-tête.
const PAR_PAQUET: usize = 15;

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

pub struct Stick {
    port: Port,
    vu: Image,
    dernier: Option<Instant>,
}

impl Stick {
    pub fn ouvrir(cote: Cote) -> io::Result<Self> {
        let port = Port::ouvrir(cote)?;
        port.debloquer();
        Ok(Self { port, vu: Image::new(), dernier: None })
    }

    fn paquet(&mut self, p: &[u8]) -> io::Result<()> {
        let mut essai = 0;
        loop {
            if let Some(d) = self.dernier {
                thread::sleep(PAUSE.saturating_sub(d.elapsed()));
            }
            self.dernier = Some(Instant::now());
            match self.port.ecrire(p) {
                Ok(()) => return Ok(()),
                Err(e) if essai == 2 || Port::parti(&e) => return Err(e),
                Err(_) => {
                    self.port.debloquer();
                    thread::sleep(Duration::from_millis(50));
                }
            }
            essai += 1;
        }
    }

    pub fn afficher(&mut self, img: &Image) -> io::Result<()> {
        self.avancer(img).map(|_| ())
    }

    /// Envoie l'image entière, pour que toutes les LED montrent le même instant : trois paquets
    /// au plus, soit 36 ms. Rend faux si rien n'a changé.
    fn avancer(&mut self, img: &Image) -> io::Result<bool> {
        let diff: Image = img.iter().filter(|(l, c)| self.vu.get(l) != Some(c)).map(|(l, c)| (*l, *c)).collect();
        for p in paquets(&diff) {
            self.paquet(&p)?;
        }
        let change = !diff.is_empty();
        self.vu.extend(diff);
        Ok(change)
    }
}

/// `01 88 81 FF` + une LED (le dessus), ou `01 08 8n FF` + n LED. Le chiffre bas du troisième octet
/// est le nombre de LED ; vérifié à l'œil de 5 à 15, donc un petit paquet répète sa dernière LED.
pub fn paquets(img: &Image) -> Vec<Vec<u8>> {
    let mut v = Vec::new();
    if let Some(c) = img.get(&0) {
        v.push([&[0x01, 0x88, 0x81, 0xFF, 0x00][..], c].concat());
    }
    let reste: Vec<_> = img.iter().filter(|(l, _)| **l != 0).collect();
    for part in reste.chunks(PAR_PAQUET) {
        let n = part.len().max(5);
        let mut p = vec![0x01, 0x08, 0x80 | n as u8, 0xFF];
        for i in 0..n {
            let (l, c) = part[i.min(part.len() - 1)];
            p.push(*l);
            p.extend(c);
        }
        v.push(p);
    }
    v
}

/// Image voulue pour un stick, partagée avec son fil d'écriture.
#[derive(Default)]
pub struct Cible {
    img: Mutex<Image>,
    reveil: Condvar,
    /// Le stick est rendu à son éclairage d'usine : Starled n'y touche plus.
    rendu: AtomicBool,
    pub erreur: Mutex<Option<String>>,
    /// Signe d'une alimentation insuffisante, s'il y en a un.
    pub alim: Mutex<Option<String>>,
}

impl Cible {
    pub fn poser(&self, i: Image) {
        let mut g = self.img.lock().unwrap();
        if *g != i {
            *g = i;
            self.reveil.notify_one();
        }
    }

    pub fn rendre(&self, oui: bool) {
        self.rendu.store(oui, Ordering::Relaxed);
        self.reveil.notify_one();
    }
}

/// Un fil par stick : suit la cible, se rebranche tout seul.
pub fn boucle(cote: Cote, cible: Arc<Cible>) {
    let mut stick: Option<Stick> = None;
    // Démarré alors que les LED sont déjà rendues : rien à redémarrer.
    let mut rendu = cible.rendu.load(Ordering::Relaxed);
    let (mut present, mut pertes, mut vu) = (false, Vec::new(), None::<Instant>);
    loop {
        if vu.is_none_or(|d| d.elapsed() > Duration::from_secs(1)) {
            vu = Some(Instant::now());
            let la = branche(cote);
            if present && !la {
                pertes.push(Instant::now());
            }
            present = la;
            *cible.alim.lock().unwrap() = avis(alimentation(cote), &mut pertes);
        }
        if cible.rendu.load(Ordering::Relaxed) {
            if !rendu {
                rendu = true;
                let r = stick.take().map_or_else(|| Port::ouvrir(cote), |s| Ok(s.port)).and_then(Port::redemarrer);
                *cible.erreur.lock().unwrap() = r.err().filter(|e| e.kind() != io::ErrorKind::NotFound).map(|e| message(&e));
            }
            thread::sleep(Duration::from_millis(300));
            continue;
        }
        rendu = false;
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
                if !branche(cote) {
                    stick = None;
                }
            }
            Err(e) => {
                // Une coupure plus courte que le passage d'une seconde compte aussi.
                if present && stick.is_some() && Port::parti(&e) {
                    pertes.push(Instant::now());
                    present = false;
                }
                stick = None;
                *cible.erreur.lock().unwrap() = Some(message(&e));
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
}

/// Trois déconnexions en dix minutes : le courant ou le câble, le plus souvent.
fn avis(vu: Option<&str>, pertes: &mut Vec<Instant>) -> Option<String> {
    pertes.retain(|d| d.elapsed() < Duration::from_secs(600));
    let cause = vu.or((pertes.len() >= 3).then_some("il se déconnecte sans arrêt"))?;
    Some(format!("Peut manquer de courant : {cause}"))
}

pub fn message(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::PermissionDenied => "LED à autoriser une fois".into(),
        io::ErrorKind::ResourceBusy => "LED déjà utilisées par un autre programme".into(),
        _ => e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avis_d_alimentation() {
        let t = Instant::now();
        assert_eq!(avis(None, &mut vec![t, t]), None);
        assert!(avis(None, &mut vec![t, t, t]).unwrap().contains("déconnecte"));
        assert!(avis(Some("hub"), &mut vec![]).unwrap().ends_with("hub"));
    }

    #[test]
    fn format_des_paquets() {
        let i = Image::from([(0, [1, 2, 3]), (4, [4, 5, 6]), (5, [7, 8, 9])]);
        assert_eq!(
            paquets(&i),
            vec![
                vec![0x01, 0x88, 0x81, 0xFF, 0, 1, 2, 3],
                vec![0x01, 0x08, 0x85, 0xFF, 4, 4, 5, 6, 5, 7, 8, 9, 5, 7, 8, 9, 5, 7, 8, 9, 5, 7, 8, 9],
            ]
        );
        assert!(paquets(&Image::new()).is_empty());
        let p = paquets(&(0..20).map(|l| (l, [l, 0, 0])).collect());
        assert_eq!(p.iter().map(|p| (p[2], p.len())).collect::<Vec<_>>(), [(0x81, 8), (0x8F, 64), (0x85, 24)]);
        assert_eq!((p[1][4], p[1][60], p[2][4], p[2][20]), (1, 15, 16, 19));
    }
}
