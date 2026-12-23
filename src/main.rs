use sc_telemetry_client::{stream, ConnectionStatus, Passphrase};
use solr_telemetrie::{
    config::Config,
    entrees, journal,
    moteur::Moteur,
    signaux::lire,
    usb::{self, Cible, Cote, Image},
    web::{self, Ordre, Partage},
};
use std::{
    env, fs,
    process::{Command, Stdio},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use tokio::{
    net::TcpListener,
    signal::unix::{signal, SignalKind},
    sync::{mpsc, watch},
};

const AIDE: &str = "solr-telemetrie : LED des SOL-R selon ce qui se passe en jeu (outil non officiel)

  solr-telemetrie           suit le jeu et sert la page de réglage http://127.0.0.1:8472
  solr-telemetrie ouvrir    pareil, et ouvre la page
  solr-telemetrie demo      joue tous les effets actifs, sans le jeu
  solr-telemetrie sticks    vérifie l'accès aux deux sticks

Phrase secrète : ~/.config/solr-telemetrie/phrase (Options du jeu > Comms, FOIP, VR).
Tout reste sur ce PC : rien n'est envoyé ailleurs, aucune action n'est faite en jeu.";

const COTES: [Cote; 2] = [Cote::Gauche, Cote::Droite];

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let r = match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => suivre(false).await,
        ["ouvrir"] => suivre(true).await,
        ["demo"] => demo(),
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
    for c in COTES {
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

fn ouvrir_sticks() -> [Arc<Cible>; 2] {
    COTES.map(|c| {
        let cible = Arc::new(Cible::default());
        if env::var_os("SOLR_SANS_LED").is_none() {
            let x = cible.clone();
            thread::spawn(move || usb::boucle(c, x));
        }
        cible
    })
}

fn demo() -> Result<(), String> {
    sticks()?;
    let cibles = ouvrir_sticks();
    let mut m = Moteur::new(Config::charger());
    let mut l: Vec<_> = m.cfg.regles.iter().filter(|r| r.actif && r.zones != ["touche"]).cloned().collect();
    l.sort_by_key(|r| -r.priorite);
    m.cfg.regles.clear();
    for r in l {
        println!("{:10} {}", r.page, r.nom);
        let n = if r.duree > 0 { r.duree as u64 + 250 } else { 1800 };
        let d = Instant::now();
        m.essayer(r, d);
        while d.elapsed() < Duration::from_millis(n) {
            montrer(&cibles, m.images(Instant::now()).0);
            thread::sleep(Duration::from_millis(20));
        }
    }
    montrer(&cibles, [0, 1].map(|_| fond()));
    thread::sleep(Duration::from_millis(500));
    Ok(())
}

fn fond() -> Image {
    (0..20).map(|l| (l, [0, 8, 24])).collect()
}

fn montrer(c: &[Arc<Cible>; 2], i: [Image; 2]) {
    for (c, i) in c.iter().zip(i) {
        c.poser(i);
    }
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

fn ouvrir_page(port: u16) {
    let r = Command::new("xdg-open")
        .arg(format!("http://127.0.0.1:{port}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut e) = r {
        thread::spawn(move || e.wait());
    }
}

async fn suivre(page: bool) -> Result<(), String> {
    let port: u16 = env::var("SOLR_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8472);
    let ecoute = match TcpListener::bind(("127.0.0.1", port)).await {
        Ok(l) => l,
        Err(_) if page => {
            println!("Déjà lancé : j'ouvre la page.");
            ouvrir_page(port);
            return Ok(());
        }
        Err(e) => return Err(format!("port {port} : {e} (outil déjà lancé ?)")),
    };
    let (otx, mut ordres) = mpsc::unbounded_channel();
    let (ftx, flux) = watch::channel("{}".to_owned());
    tokio::spawn(web::servir(ecoute, Arc::new(Partage { ordres: otx, flux, port })));
    println!("Réglages : http://127.0.0.1:{port}");
    if page {
        ouvrir_page(port);
    }

    let mut m = Moteur::new(Config::charger());
    let (btx, mut boutons) = mpsc::unbounded_channel();
    for c in COTES {
        let tx = btx.clone();
        thread::spawn(move || entrees::boucle(c, tx));
    }
    let (jtx, mut destructions) = mpsc::unbounded_channel();
    let dossier = m.cfg.dossier_jeu.clone();
    thread::spawn(move || journal::boucle(dossier, jtx));

    let addr = env::var("SOLR_ADRESSE").unwrap_or_else(|_| "127.0.0.1:2942".into());
    let (tx, mut rx) = stream::channels();
    let (phrase, mut erreur) = match phrase() {
        Ok(p) => (Some(p), String::new()),
        Err(e) => (None, e),
    };
    // Sans phrase, l'outil sert quand même à régler et essayer les effets.
    let tache = phrase.map(|p| {
        stream::spawn(stream::Dial { addr, passphrase: Some(p), after_rejection: false, fast_until: None }, tx)
    });
    if !erreur.is_empty() {
        eprintln!("{erreur}");
    }
    let cibles = ouvrir_sticks();
    let mut tic = tokio::time::interval(Duration::from_millis(20));
    tic.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut arret = signal(SignalKind::interrupt()).map_err(|e| e.to_string())?;
    let mut fin = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;
    let mut relie = false;
    let mut dernier = serde_json::Value::Null;
    let mut appuis = 0u64;
    println!("En attente du jeu…");
    loop {
        tokio::select! {
            _ = arret.recv() => break,
            _ = fin.recv() => break,
            r = rx.frames.changed(), if tache.is_some() && erreur.is_empty() => {
                if r.is_err() {
                    erreur = "le client de télémétrie s'est arrêté".into();
                } else {
                    let s = rx.frames.borrow_and_update().as_ref().map(|f| lire(f, &m.s));
                    for e in m.trame(s, Instant::now()) {
                        journaliser(e, &m);
                    }
                }
            }
            Some((b, v)) = boutons.recv() => {
                m.bouton(b, v, Instant::now());
                if v {
                    appuis += 1;
                    dernier = serde_json::json!([appuis, b.0, b.1]);
                }
            }
            Some((classe, auto)) = destructions.recv() => {
                if m.destruction(&classe, auto, Instant::now()) {
                    println!("Ton vaisseau est détruit");
                }
            }
            Some(o) = ordres.recv() => match o {
                Ordre::Lire(tx) => { let _ = tx.send(serde_json::to_string(&m.cfg).unwrap_or_default()); }
                Ordre::Ecrire(c, tx) => {
                    let r = c.verifier().and_then(|_| c.enregistrer().map_err(|e| e.to_string()));
                    if r.is_ok() { m.cfg = *c; }
                    let _ = tx.send(r);
                }
                Ordre::Essai(r) => m.essayer(*r, Instant::now()),
                Ordre::Quitter => break,
            },
            _ = tic.tick() => {}
        }
        let (img, etats) = m.images(Instant::now());
        if ftx.receiver_count() > 1 {
            let mut e: Vec<_> = etats.into_iter().collect();
            e.sort_unstable();
            let h = |i: &Image| i.values().map(|[r, v, b]| format!("{r:02x}{v:02x}{b:02x}")).collect::<Vec<_>>();
            let t = serde_json::json!({
                "g": h(&img[0]), "d": h(&img[1]), "etats": e, "bouton": dernier, "relie": relie,
                "vaisseau": m.s.vaisseau, "erreur": erreur,
                "sticks": cibles.each_ref().map(|c| c.erreur.lock().unwrap().clone()),
            }).to_string();
            ftx.send_if_modified(|v| { let n = *v != t; if n { *v = t } n });
        }
        montrer(&cibles, img);
        let etat = rx.status.borrow().clone();
        match etat {
            ConnectionStatus::Unauthenticated if erreur.is_empty() => {
                erreur = "le jeu refuse la phrase secrète, recopie-la depuis les options".into();
                eprintln!("{erreur}");
            }
            ConnectionStatus::Connected if !relie => {
                relie = true;
                println!("Relié au jeu");
            }
            ConnectionStatus::Disconnected { .. } if relie => {
                relie = false;
                println!("Jeu déconnecté, en attente…");
            }
            _ => {}
        }
    }
    if let Some(t) = tache {
        t.abort();
    }
    montrer(&cibles, [0, 1].map(|_| fond()));
    tokio::time::sleep(Duration::from_millis(500)).await;
    // Les fils de lecture bloquent sur les joysticks : on n'attend pas leur fin.
    std::process::exit(0)
}

fn journaliser(e: &str, m: &Moteur) {
    let v = |id| m.s.valeurs.get(id).map_or("?".into(), |x: &f32| format!("{:.0} %", x * 100.0));
    match e {
        "monte" => println!("À bord : {} (coque {})", m.s.vaisseau, v("coque")),
        "degat_coque" => println!("Coque touchée : {}", v("coque")),
        "degat_bouclier" => println!("Bouclier touché : {}", v("bouclier")),
        _ => {
            if let Some(c) = solr_telemetrie::signaux::CATALOGUE.iter().find(|c| c.0 == e) {
                println!("{}", c.2);
            }
        }
    }
}
