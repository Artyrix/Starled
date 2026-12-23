use sc_telemetry_client::{stream, ConnectionStatus, Passphrase};
use starled::{
    config::Config,
    entrees, journal,
    moteur::Moteur,
    signaux::lire,
    simu::Simu,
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
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    signal::unix::{signal, SignalKind},
    sync::{mpsc, watch},
};

const AIDE: &str = "Starled : LED des SOL-R selon ce qui se passe en jeu (outil non officiel)

  starled           suit le jeu et sert la page de réglage http://127.0.0.1:8490
  starled ouvrir    pareil, et ouvre la page
  starled test      pareil, sur la page de test
  starled demo      joue tous les effets actifs, sans le jeu
  starled sticks    vérifie l'accès aux deux sticks

Phrase secrète : ~/.config/starled/phrase (Options du jeu > Comms, FOIP, VR).
Tout reste sur ce PC : rien n'est envoyé ailleurs, aucune action n'est faite en jeu.";

const COTES: [Cote; 2] = [Cote::Gauche, Cote::Droite];

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    if let Err(e) = Config::reprendre_anciens() {
        eprintln!("anciens réglages non repris : {e}");
    }
    let a: Vec<String> = env::args().skip(1).collect();
    let r = match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => suivre(None).await,
        ["ouvrir"] => suivre(Some("")).await,
        ["test"] => suivre(Some("#Test")).await,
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
        if env::var_os("STARLED_SANS_LED").is_none() {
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
            montrer(&cibles, pour_led(m.images(Instant::now()).0, m.cfg.teinte));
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

fn pour_led(i: [Image; 2], force: f32) -> [Image; 2] {
    i.map(|i| i.into_iter().map(|(l, c)| (l, starled::palette::pour_led(c, force))).collect())
}

fn montrer(c: &[Arc<Cible>; 2], i: [Image; 2]) {
    for (c, i) in c.iter().zip(i) {
        c.poser(i);
    }
}

fn phrase() -> Result<Passphrase, String> {
    let p = env::var("STARLED_PHRASE_FICHIER").unwrap_or_else(|_| {
        format!("{}/.config/starled/phrase", env::var("HOME").unwrap_or_default())
    });
    let t = fs::read_to_string(&p).map_err(|_| format!("Phrase secrète manquante : copie celle des options du jeu dans {p}"))?;
    Passphrase::parse(&t)
        .map_err(|e| format!("phrase secrète invalide : {e}"))?
        .ok_or_else(|| format!("{p} est vide"))
}

/// Est-ce notre outil qui écoute sur ce port ?
async fn est_nous(port: u16) -> bool {
    let essai = async {
        let mut s = TcpStream::connect(("127.0.0.1", port)).await?;
        s.write_all(format!("GET /qui HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").as_bytes()).await?;
        let mut r = Vec::new();
        s.take(1000).read_to_end(&mut r).await?;
        std::io::Result::Ok(r.ends_with(b"starled"))
    };
    matches!(tokio::time::timeout(Duration::from_secs(1), essai).await, Ok(Ok(true)))
}

fn ouvrir_page(port: u16, ancre: &str) {
    let r = Command::new("xdg-open")
        .arg(format!("http://127.0.0.1:{port}/{ancre}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut e) = r {
        thread::spawn(move || e.wait());
    }
}

async fn suivre(page: Option<&str>) -> Result<(), String> {
    let fixe: Option<u16> = env::var("STARLED_PORT").ok().and_then(|p| p.parse().ok());
    let mut trouve = None;
    for port in fixe.map_or(8490..=8499, |p| p..=p) {
        match TcpListener::bind(("127.0.0.1", port)).await {
            Ok(l) => {
                trouve = Some((l, port));
                break;
            }
            Err(_) if est_nous(port).await => {
                println!("Déjà lancé : http://127.0.0.1:{port}");
                if let Some(a) = page {
                    ouvrir_page(port, a);
                }
                return Ok(());
            }
            Err(_) => {} // pris par un autre programme
        }
    }
    let (ecoute, port) = trouve.ok_or("aucun port libre pour la page de réglage")?;
    let (otx, mut ordres) = mpsc::unbounded_channel();
    let (ftx, flux) = watch::channel("{}".to_owned());
    tokio::spawn(web::servir(ecoute, Arc::new(Partage { ordres: otx, flux, port })));
    println!("Réglages : http://127.0.0.1:{port}");
    if let Some(a) = page {
        ouvrir_page(port, a);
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

    let addr = env::var("STARLED_ADRESSE").unwrap_or_else(|_| "127.0.0.1:2942".into());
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
    // STARLED_JOURNAL=1 : note chaque changement d'état, pour comprendre ce que le jeu envoie.
    let suivi = env::var_os("STARLED_JOURNAL").is_some();
    let mut avant = std::collections::HashSet::new();
    let origine = Instant::now();
    let mut simu: Option<(Box<Simu>, Instant)> = None;
    println!("En attente du jeu…");
    loop {
        tokio::select! {
            _ = arret.recv() => break,
            _ = fin.recv() => break,
            r = rx.frames.changed(), if tache.is_some() && erreur.is_empty() => {
                if r.is_err() {
                    erreur = "le client de télémétrie s'est arrêté".into();
                } else if simu.is_some() {
                    let _ = rx.frames.borrow_and_update(); // le test a la main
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
                Ordre::Essai(Some(r)) => m.essayer(*r, Instant::now()),
                Ordre::Essai(None) => m.arreter_essai(),
                Ordre::Convertir(r, tx) => {
                    let a = starled::moteur::decouper(&m.resoudre(*r), &m.cfg.palette(m.marque()));
                    let _ = tx.send(serde_json::to_string(&a).unwrap_or_default());
                }
                Ordre::Etape(e) => m.apercu(e.map(|e| *e), Instant::now()),
                Ordre::Simu(x) => {
                    m.simuler(x.is_some());
                    simu = x.map(|x| (x, Instant::now()));
                }
                Ordre::Evt(id) => if simu.is_some() { evenement(&mut m, &id) },
                Ordre::Suivre(s) => m.suivre(s.map(|s| *s), Instant::now()),
                Ordre::Lancer(b, Some((n, s))) => m.declencher(&b, n, s),
                Ordre::Lancer(b, None) => m.relancer(&b),
                Ordre::Quitter => break,
            },
            _ = tic.tick() => {
                // Page de test fermée : on revient au vrai jeu.
                if simu.as_ref().is_some_and(|x| x.1.elapsed() > Duration::from_secs(5)) {
                    simu = None;
                    m.simuler(false);
                }
                if let Some((x, _)) = &simu {
                    let t = Instant::now();
                    m.tir_force = x.tir;
                    m.armer(x.autodestruction && x.vaisseau, t);
                    let s = lire(&x.trame(), &m.s);
                    m.trame(Some(s), t);
                }
            }
        }
        let (img, etats) = m.images(Instant::now());
        if suivi && etats != avant {
            let plus: Vec<_> = etats.difference(&avant).collect();
            let moins: Vec<_> = avant.difference(&etats).collect();
            println!("[{:.1}] +{plus:?} -{moins:?}", origine.elapsed().as_secs_f32());
            avant = etats.clone();
        }
        if ftx.receiver_count() > 1 {
            let mut e: Vec<_> = etats.into_iter().collect();
            e.sort_unstable();
            let h = |i: &Image| i.values().map(|[r, v, b]| format!("{r:02x}{v:02x}{b:02x}")).collect::<Vec<_>>();
            let t = serde_json::json!({
                "g": h(&img[0]), "d": h(&img[1]), "etats": e, "bouton": dernier, "relie": relie, "simu": simu.is_some(),
                "vaisseau": m.s.vaisseau, "marque": m.marque(), "erreur": erreur, "bp": m.observation,
                "sticks": cibles.each_ref().map(|c| c.erreur.lock().unwrap().clone()),
            }).to_string();
            ftx.send_if_modified(|v| { let n = *v != t; if n { *v = t } n });
        }
        montrer(&cibles, pour_led(img, m.cfg.teinte));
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

fn evenement(m: &mut Moteur, id: &str) {
    let t = Instant::now();
    match id {
        "detruit" => {
            m.armer(false, t);
            m.evenement("detruit", t);
        }
        "mort" | "a_terre" => {
            m.s.etats.remove("mort");
            m.s.etats.remove("a_terre");
            m.s.etats.insert(if id == "mort" { "mort" } else { "a_terre" });
        }
        "reapparition" => {
            m.s.etats.remove("mort");
            m.s.etats.remove("a_terre");
            m.evenement("reapparition", t);
        }
        _ => {}
    }
}

fn journaliser(e: &str, m: &Moteur) {
    let v = |id| m.s.valeurs.get(id).map_or("?".into(), |x: &f32| format!("{:.0} %", x * 100.0));
    match e {
        "monte" => println!("À bord : {} (coque {})", m.s.vaisseau, v("coque")),
        "degat_coque" => println!("Coque touchée : {}", v("coque")),
        "degat_bouclier" => println!("Bouclier touché : {}", v("bouclier")),
        _ => {
            if let Some(c) = starled::signaux::CATALOGUE.iter().find(|c| c.0 == e) {
                println!("{}", c.2);
            }
        }
    }
}
