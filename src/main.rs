use sc_telemetry_client::{stream, ConnectionStatus, Passphrase};
use starled::{
    config::{self, Config},
    entrees, journal,
    moteur::Moteur,
    signaux::lire,
    simu::Simu,
    systeme, virtuel,
    usb::{self, Cible, Cote, Image},
    web::{self, Ordre, Partage},
};
use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    process::Stdio,
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{mpsc, watch},
};

const AIDE: &str = "Starled : LED des SOL-R selon ce qui se passe en jeu (outil non officiel)

  starled           suit le jeu et sert la page de réglage http://127.0.0.1:8490
  starled ouvrir    pareil, et ouvre la page
  starled test      pareil, sur la page de test
  starled moteur    pour l'application du bureau : remplace celui qui tourne, s'arrête avec elle
  starled demo      joue tous les effets actifs, sans le jeu
  starled sticks    vérifie l'accès aux deux sticks
  starled autoriser ouvre l'accès aux LED (une fois, demande l'accord du système)
  starled defaire   Windows : retire le pilote des LED

Phrase secrète : page Réglages (Options du jeu > Comms, FOIP, VR).
Tout reste sur ce PC : rien n'est envoyé ailleurs, aucune action n'est faite en jeu.";

const COTES: [Cote; 2] = [Cote::Gauche, Cote::Droite];

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    if let Err(e) = Config::reprendre_anciens() {
        eprintln!("anciens réglages non repris : {e}");
    }
    let a: Vec<String> = env::args().skip(1).collect();
    let mut admin = Ok(());
    let r = match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => suivre(None, false).await,
        ["ouvrir"] => suivre(Some(""), false).await,
        ["test"] => suivre(Some("#Test"), false).await,
        ["moteur"] => suivre(None, true).await,
        ["demo"] => demo(),
        ["sticks"] => sticks(),
        ["autoriser"] => systeme::autoriser(),
        ["defaire"] => systeme::defaire(),
        [c] if systeme::commande_admin(c).is_some_and(|r| { admin = r; true }) => admin,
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
            let _ = thread::Builder::new().name(format!("LED {}", c.nom())).spawn(move || usb::boucle(c, x));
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

fn fichier_phrase() -> PathBuf {
    env::var("STARLED_PHRASE_FICHIER").map_or_else(|_| config::dossier().join("phrase"), PathBuf::from)
}

fn lire_phrase(t: &str) -> Result<Passphrase, String> {
    Passphrase::parse(t).map_err(|e| format!("phrase secrète invalide : {e}"))?.ok_or_else(|| "la phrase secrète est vide".into())
}

fn phrase() -> Result<Passphrase, String> {
    let t = fs::read_to_string(fichier_phrase()).map_err(|_| "Phrase secrète manquante : colle-la dans Réglages")?;
    lire_phrase(&t)
}

/// Lisible par l'utilisateur seulement.
fn garder_phrase(t: &str) -> std::io::Result<()> {
    let p = fichier_phrase();
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    let neuf = p.with_extension("tmp");
    let _ = fs::remove_file(&neuf);
    systeme::fichier_prive(&neuf)?.write_all(t.as_bytes())?;
    fs::rename(neuf, p)
}

/// Demande à l'outil déjà lancé de laisser sa place.
async fn chasser(port: u16) {
    if let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)).await {
        let r = format!("POST /quitter HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-Starled: 1\r\nContent-Length: 0\r\n\r\n");
        let _ = s.write_all(r.as_bytes()).await;
        let _ = s.read(&mut [0; 64]).await;
    }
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
    let r = systeme::ouvreur(&format!("http://127.0.0.1:{port}/{ancre}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut e) = r {
        thread::spawn(move || e.wait());
    }
}

async fn suivre(page: Option<&str>, moteur: bool) -> Result<(), String> {
    let fixe: Option<u16> = env::var("STARLED_PORT").ok().and_then(|p| p.parse().ok());
    let mut trouve = None;
    for port in fixe.map_or(8490..=8499, |p| p..=p) {
        let mut essai = TcpListener::bind(("127.0.0.1", port)).await;
        if moteur && essai.is_err() && est_nous(port).await {
            chasser(port).await;
            for _ in 0..30 {
                tokio::time::sleep(Duration::from_millis(100)).await;
                essai = TcpListener::bind(("127.0.0.1", port)).await;
                if essai.is_ok() {
                    break;
                }
            }
        }
        match essai {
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
    if moteur {
        starled::arreter_si_plantage();
        // L'application tient l'autre bout : quand elle disparaît, on s'arrête aussi.
        let tx = otx.clone();
        thread::spawn(move || {
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            let _ = tx.send(Ordre::Quitter);
        });
    }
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
    let unique = Arc::new(virtuel::Etat::new());
    let u = unique.clone();
    thread::spawn(move || systeme::boucle_virtuelle(&u, btx));
    let (jtx, mut destructions) = mpsc::unbounded_channel();
    let dossier = Arc::new(Mutex::new(m.cfg.dossier_jeu.clone()));
    let d = dossier.clone();
    thread::spawn(move || journal::boucle(d, jtx));
    let jeu = Arc::new(AtomicBool::new(false));
    let j = jeu.clone();
    thread::spawn(move || loop {
        j.store(systeme::jeu_lance(), Ordering::Relaxed);
        thread::sleep(Duration::from_secs(2));
    });

    let addr = env::var("STARLED_ADRESSE").unwrap_or_else(|_| "127.0.0.1:2942".into());
    // Sans phrase, l'outil sert quand même à régler et essayer les effets.
    let relier = || {
        let (tx, rx) = stream::channels();
        let (tache, erreur) = match phrase() {
            Ok(p) => (Some(stream::spawn(stream::Dial { addr: addr.clone(), passphrase: Some(p), after_rejection: false, fast_until: None }, tx)), String::new()),
            Err(e) => (None, e),
        };
        (rx, tache, erreur)
    };
    let (mut rx, mut tache, mut erreur) = relier();
    if !erreur.is_empty() {
        eprintln!("{erreur}");
    }
    let cibles = ouvrir_sticks();
    let mut tic = tokio::time::interval(Duration::from_millis(20));
    tic.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let arret = systeme::attendre_arret();
    tokio::pin!(arret);
    let mut relie = false;
    let mut dernier = serde_json::Value::Null;
    let mut appuis = 0u64;
    // Changements de preset faits depuis un joystick, pour que la page suive.
    let mut presets = 0u64;
    // STARLED_JOURNAL=1 : note chaque changement d'état, pour comprendre ce que le jeu envoie.
    let suivi = env::var_os("STARLED_JOURNAL").is_some();
    let mut avant = std::collections::HashSet::new();
    let origine = Instant::now();
    // Présent : les joysticks sont rendus à leur éclairage d'usine.
    let marque = config::dossier().join("usine");
    let mut rendus = env::var_os("STARLED_SANS_LED").is_none() && marque.exists();
    cibles.iter().for_each(|c| c.rendre(rendus));
    let mut simu: Option<(Box<Simu>, Instant)> = None;
    // Une modification s'applique tout de suite ; le disque suit quand ça se calme.
    let mut a_sauver: Option<Instant> = None;
    let mut rebrancher = false;
    let mut panne = String::new();
    println!("En attente du jeu…");
    loop {
        tokio::select! {
            _ = &mut arret => break,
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
            Some((c, g)) = boutons.recv() => {
                if m.geste(c, g, Instant::now()) {
                    presets += 1;
                    a_sauver.get_or_insert(Instant::now());
                }
                if let entrees::Geste::Bouton(n, true) = g {
                    appuis += 1;
                    dernier = serde_json::json!([appuis, c, n]);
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
                    let r = c.verifier();
                    if r.is_ok() {
                        *dossier.lock().unwrap() = c.dossier_jeu.clone();
                        m.cfg = *c;
                        a_sauver.get_or_insert(Instant::now());
                    }
                    let _ = tx.send(r);
                }
                Ordre::Essai(Some(e)) if e.continu => m.essayer_en_continu(e.regle, Instant::now()),
                Ordre::Essai(Some(e)) => m.essayer(e.regle, Instant::now()),
                Ordre::Etat(tx) => {
                    let sticks: Vec<_> = (0..2)
                        .map(|k| serde_json::json!({ "branche": systeme::branche(COTES[k]), "erreur": cibles[k].erreur.lock().unwrap().clone(), "alim": cibles[k].alim.lock().unwrap().clone() }))
                        .collect();
                    let uni = {
                        let e = unique.lock().unwrap();
                        serde_json::json!({ "actif": e.reglage.actif, "en_marche": e.en_marche, "erreur": e.erreur, "interdits": e.interdits })
                    };
                    let _ = tx.send(serde_json::json!({
                        "version": env!("CARGO_PKG_VERSION"), "jeu": jeu.load(Ordering::Relaxed), "relie": relie,
                        "langue": m.cfg.langue, "journal": m.cfg.dossier_jeu.join("Game.log").exists(), "phrase": tache.is_some(),
                        "a_bord": relie && m.s.etats.contains("aux_commandes"), "vaisseau": m.s.vaisseau,
                        "erreur": if panne.is_empty() { &erreur } else { &panne }, "test": m.en_test() || simu.is_some(),
                        "sticks": sticks, "usine": rendus, "unique": uni,
                    }).to_string());
                }
                Ordre::VirtuelVu => unique.lock().unwrap().vu = Some(Instant::now()),
                Ordre::Virtuel(v, tx) => {
                    let mut e = unique.lock().unwrap();
                    let neuf = virtuel::Reglage { actif: v.actif && cfg!(target_os = "linux"), axes: v.axes, appareils: e.reglage.appareils.clone() };
                    let r = neuf.verifier().and_then(|_| neuf.enregistrer().map_err(|e| e.to_string()));
                    if r.is_ok() {
                        e.reglage = neuf;
                    }
                    let _ = tx.send(r);
                }
                Ordre::Usine(oui, tx) => {
                    rendus = oui;
                    if oui {
                        // Le fond d'abord : il reste si le stick garde ses couleurs au redémarrage.
                        let _ = fs::create_dir_all(config::dossier()).and_then(|_| fs::write(&marque, ""));
                    } else {
                        let _ = fs::remove_file(&marque);
                    }
                    cibles.iter().for_each(|c| c.rendre(oui));
                    thread::spawn(move || {
                        // Les fils des LED lâchent les sticks avant qu'on retire le pilote.
                        thread::sleep(Duration::from_millis(1500));
                        let _ = tx.send(if oui { systeme::defaire() } else { Ok(()) });
                    });
                }
                Ordre::Phrase(t, tx) => {
                    let r = lire_phrase(&t).and_then(|_| garder_phrase(&t).map_err(|e| e.to_string()));
                    rebrancher = r.is_ok();
                    let _ = tx.send(r);
                }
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
                if a_sauver.is_some_and(|d| d.elapsed() > Duration::from_millis(800)) {
                    a_sauver = None;
                    panne = m.cfg.enregistrer().err().map_or(String::new(), |e| format!("réglages non enregistrés : {e}"));
                }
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
        if std::mem::take(&mut rebrancher) {
            if let Some(t) = tache.take() {
                t.abort();
            }
            (rx, tache, erreur) = relier();
            relie = false;
            m.trame(None, Instant::now());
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
            let virt = { let e = unique.lock().unwrap(); if e.regarde() { e.json() } else { serde_json::Value::Null } };
            let mut en_cours: Vec<_> = m.effets.vus.keys().filter(|x| m.effets.joue(x, Duration::ZERO)).cloned().collect();
            en_cours.sort_unstable();
            let h = |i: &Image| i.values().map(|[r, v, b]| format!("{r:02x}{v:02x}{b:02x}")).collect::<Vec<_>>();
            let t = serde_json::json!({
                "g": h(&img[0]), "d": h(&img[1]), "etats": e, "effets": en_cours, "bouton": dernier, "axes": m.axes_json(), "preset": [presets, m.cfg.preset], "relie": relie, "simu": simu.is_some(),
                "vaisseau": m.s.vaisseau, "marque": m.marque(), "usine": rendus, "unique": virt, "erreur": if panne.is_empty() { &erreur } else { &panne }, "bp": m.observation,
                "sticks": cibles.each_ref().map(|c| c.erreur.lock().unwrap().clone()),
                "alim": cibles.each_ref().map(|c| c.alim.lock().unwrap().clone()),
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
    if a_sauver.is_some() {
        if let Err(e) = m.cfg.enregistrer() {
            eprintln!("réglages non enregistrés : {e}");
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
