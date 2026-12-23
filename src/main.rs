use solr_telemetrie::{
    etat::{extraire, tout, Moteur, Vaisseau},
    usb::{self, Cote, Image},
};
use sc_telemetry_client::{stream, ConnectionStatus, Passphrase};
use std::{
    env, fs,
    sync::mpsc::{channel, Sender},
    thread,
    time::{Duration, Instant},
};

const AIDE: &str = "solr-telemetrie : LED des SOL-R selon l'état du vaisseau (outil non officiel)

  solr-telemetrie                 suit le jeu (Ctrl+C pour arrêter)
  solr-telemetrie demo            montre chaque état, sans le jeu
  solr-telemetrie couleur RRVVBB  met toutes les LED de cette couleur
  solr-telemetrie sticks          vérifie l'accès aux deux sticks

Phrase secrète : ~/.config/solr-telemetrie/phrase (Options du jeu > Comms, FOIP, VR).
Tout reste sur ce PC : rien n'est enregistré ni envoyé ailleurs.";

struct Sticks(Vec<Sender<Image>>, Image);

impl Sticks {
    fn ouvrir() -> Self {
        if env::var_os("SOLR_SANS_LED").is_some() {
            return Self(Vec::new(), Image::new()); // tests
        }
        let v = [Cote::Gauche, Cote::Droite].map(|c| {
            let (tx, rx) = channel();
            thread::spawn(move || usb::boucle(c, rx));
            tx
        });
        Self(v.into(), Image::new())
    }
    fn montrer(&mut self, i: Image) {
        if i != self.1 {
            for s in &self.0 {
                let _ = s.send(i.clone());
            }
            self.1 = i;
        }
    }
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let r = match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => suivre().await,
        ["demo"] => demo(),
        ["couleur", c] => couleur(c),
        ["sticks"] => sticks(),
        _ => {
            println!("{AIDE}");
            Ok(())
        }
    };
    if let Err(e) = r {
        eprintln!("Erreur : {e}");
        std::process::exit(1);
    }
}

fn sticks() -> Result<(), String> {
    let mut ok = true;
    for c in [Cote::Gauche, Cote::Droite] {
        match usb::Stick::ouvrir(c) {
            Ok(_) => println!("Stick {} : accès aux LED OK", c.nom()),
            Err(e) => {
                ok = false;
                println!("Stick {} : {}", c.nom(), usb::message(&e));
            }
        }
    }
    if ok { Ok(()) } else { Err("un stick au moins est inaccessible".into()) }
}

fn couleur(c: &str) -> Result<(), String> {
    let n = u32::from_str_radix(c.trim_start_matches('#'), 16)
        .ok()
        .filter(|n| *n <= 0xFF_FFFF)
        .ok_or("couleur attendue : RRVVBB, par exemple 0050FF")?;
    let [_, r, v, b] = n.to_be_bytes();
    for c in [Cote::Gauche, Cote::Droite] {
        usb::Stick::ouvrir(c)
            .and_then(|mut s| s.afficher(&tout([r, v, b])))
            .map_err(|e| format!("stick {} : {}", c.nom(), usb::message(&e)))?;
    }
    Ok(())
}

fn demo() -> Result<(), String> {
    sticks()?;
    let base = Vaisseau {
        nom: "Démo".into(),
        coque: Some(1.0),
        boucliers: Some([1.0; 4]),
        bouclier_allume: true,
        allume: true,
        mode: 2,
        ..Default::default()
    };
    let v = |f: &dyn Fn(&mut Vaisseau)| {
        let mut n = base.clone();
        f(&mut n);
        Some(n)
    };
    let scenes = [
        ("À pied : bleu nuit", None),
        ("Vaisseau intact, mode SCM", v(&|_| {})),
        ("Mode navigation", v(&|n| n.mode = 1)),
        ("Bouclier avant à 40 %", v(&|n| n.boucliers = Some([0.4, 1.0, 1.0, 1.0]))),
        ("Bouclier avant tombé", v(&|n| n.boucliers = Some([0.0, 1.0, 1.0, 1.0]))),
        ("Coque touchée, 60 %", v(&|n| { n.boucliers = Some([0.0, 1.0, 1.0, 1.0]); n.coque = Some(0.6) })),
        ("Missile en approche", v(&|n| { n.coque = Some(0.6); n.missile = true })),
        ("Coque critique, 15 %", v(&|n| { n.boucliers = Some([0.0; 4]); n.coque = Some(0.15) })),
        ("Retour au calme", None),
    ];
    let (mut s, mut m, debut) = (Sticks::ouvrir(), Moteur::default(), Instant::now());
    for (texte, etat) in scenes {
        println!("{texte}");
        m.recevoir(etat, Instant::now());
        for _ in 0..60 {
            s.montrer(m.image(Instant::now(), debut.elapsed().as_millis()));
            thread::sleep(Duration::from_millis(50));
        }
    }
    Ok(())
}

fn phrase() -> Result<Passphrase, String> {
    let p = env::var("SOLR_PHRASE_FICHIER").unwrap_or_else(|_| {
        format!("{}/.config/solr-telemetrie/phrase", env::var("HOME").unwrap_or_default())
    });
    let t = fs::read_to_string(&p).map_err(|e| format!("{p} : {e}"))?;
    Passphrase::parse(&t)
        .map_err(|e| format!("phrase secrète invalide : {e}"))?
        .ok_or_else(|| format!("{p} est vide"))
}

async fn suivre() -> Result<(), String> {
    let addr = env::var("SOLR_ADRESSE").unwrap_or_else(|_| "127.0.0.1:2942".into());
    let (tx, mut rx) = stream::channels();
    let tache = stream::spawn(
        stream::Dial { addr, passphrase: Some(phrase()?), after_rejection: false, fast_until: None },
        tx,
    );
    let (mut s, mut m, debut) = (Sticks::ouvrir(), Moteur::default(), Instant::now());
    let mut tic = tokio::time::interval(Duration::from_millis(50));
    tic.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // Écoutes gardées pendant toute la boucle : recréées à chaque tour, elles perdaient des signaux.
    use tokio::signal::unix::{signal, SignalKind};
    let mut arret = signal(SignalKind::interrupt()).map_err(|e| e.to_string())?;
    let mut fin = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;
    let mut connecte = false;
    println!("En attente du jeu…");
    loop {
        tokio::select! {
            _ = arret.recv() => break,
            _ = fin.recv() => break,
            r = rx.frames.changed() => {
                if r.is_err() { return Err("le client de télémétrie s'est arrêté".into()); }
                let v = rx.frames.borrow_and_update().as_ref().and_then(extraire);
                for l in m.recevoir(v, Instant::now()) { println!("{l}"); }
            }
            _ = tic.tick() => {}
        }
        s.montrer(m.image(Instant::now(), debut.elapsed().as_millis()));
        let etat = rx.status.borrow().clone();
        match etat {
            ConnectionStatus::Unauthenticated => {
                return Err("le jeu refuse la phrase secrète, recopie-la depuis les options".into())
            }
            ConnectionStatus::Connected if !connecte => {
                connecte = true;
                println!("Relié au jeu");
            }
            ConnectionStatus::Disconnected { .. } if connecte => {
                connecte = false;
                println!("Jeu déconnecté, en attente…");
            }
            _ => {}
        }
    }
    tache.abort();
    s.montrer(tout([0, 10, 25]));
    tokio::time::sleep(Duration::from_millis(500)).await;
    Ok(())
}
