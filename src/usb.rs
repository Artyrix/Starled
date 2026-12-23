//! Écriture des LED des SOL-R (interface 1, séparée du joystick).
//! Protocole : gort818/solr-led et Sammmy1036/SOL-R-LED-Studio.
use crate::systeme::{branche, Port};
use std::{
    collections::BTreeMap,
    io,
    sync::{atomic::{AtomicBool, Ordering}, Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

pub type Rgb = [u8; 3];
pub type Image = BTreeMap<u8, Rgb>;

const PAUSE: Duration = Duration::from_millis(15);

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
    age: BTreeMap<u8, u64>,
    tour: u64,
    pouce: bool,
}

impl Stick {
    pub fn ouvrir(cote: Cote) -> io::Result<Self> {
        Ok(Self { port: Port::ouvrir(cote)?, vu: Image::new(), age: BTreeMap::new(), tour: 0, pouce: false })
    }

    fn paquet(&self, p: &[u8]) -> io::Result<()> {
        let mut essai = 0;
        loop {
            let r = self.port.ecrire(p);
            // Vide les réponses du stick, sinon il finit par se bloquer.
            let mut b = [0u8; 64];
            for _ in 0..8 {
                if !matches!(self.port.lire(&mut b), Ok(n) if n > 0) {
                    break;
                }
            }
            match r {
                Ok(()) => return Ok(()),
                Err(e) if essai == 2 || Port::parti(&e) => return Err(e),
                Err(e) => {
                    self.port.debloquer(&e);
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
    /// Le stick est rendu à son éclairage d'usine : Starled n'y touche plus.
    rendu: AtomicBool,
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
    loop {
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
                stick = None;
                *cible.erreur.lock().unwrap() = Some(message(&e));
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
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
}
