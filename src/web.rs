//! Page de réglage, servie sur ce PC seulement (127.0.0.1).
use crate::{blueprint::{Blueprint, GENRES}, moteur::Suivi, anim::{position, ANIMS}, config::{Config, Etape, Regle, PAGES, TOUCHES, ZONES}, palette::{MARQUES, ROLES}, signaux::CATALOGUE};
use crate::simu::Simu;
use serde_json::json;
use std::{io, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{mpsc, oneshot, watch},
};

pub enum Ordre {
    Lire(oneshot::Sender<String>),
    Ecrire(Box<Config>, oneshot::Sender<Result<(), String>>),
    /// None = arrêter l'essai.
    Essai(Option<Box<Essai>>),
    /// Résumé pour l'application du bureau.
    Etat(oneshot::Sender<String>),
    Phrase(String, oneshot::Sender<Result<(), String>>),
    /// Rendre les joysticks à leur éclairage d'usine, ou les reprendre.
    Usine(bool, oneshot::Sender<Result<(), String>>),
    /// Bêta « joystick unique » : interrupteur et choix des axes.
    Virtuel(ReglageVirtuel, oneshot::Sender<Result<(), String>>),
    /// La page du joystick unique est ouverte.
    VirtuelVu,
    Etape(Option<Box<Etape>>),
    Convertir(Box<Regle>, oneshot::Sender<String>),
    /// État simulé, à renouveler ; None = fin du test.
    Simu(Option<Box<Simu>>),
    /// Évènement simulé que la télémétrie ne porte pas dans son état.
    Evt(String),
    /// Blueprint ouvert dans l'éditeur.
    Suivre(Option<Box<Suivi>>),
    /// (blueprint, bloc, sortie) ; sans bloc, remet le blueprint à zéro.
    Lancer(String, Option<(u32, String)>),
    Quitter,
}

static MODELES: std::sync::LazyLock<Vec<Blueprint>> =
    std::sync::LazyLock::new(|| serde_json::from_str(include_str!("modeles.json")).expect("modeles.json"));

#[derive(serde::Deserialize)]
pub struct Essai {
    pub regle: Regle,
    /// En boucle, jusqu'à l'arrêt.
    #[serde(default)]
    pub continu: bool,
}

#[derive(serde::Deserialize)]
pub struct ReglageVirtuel {
    pub actif: bool,
    pub axes: [Option<crate::virtuel::Source>; crate::virtuel::AXES],
}

pub struct Partage {
    pub ordres: mpsc::UnboundedSender<Ordre>,
    pub flux: watch::Receiver<String>,
    pub port: u16,
}

const FICHIERS: &[(&str, &str, &[u8])] = &[
    ("/", "text/html; charset=utf-8", include_bytes!("page/index.html")),
    ("/style.css", "text/css; charset=utf-8", include_bytes!("page/style.css")),
    ("/app.js", "text/javascript; charset=utf-8", include_bytes!("page/app.js")),
    ("/langue.js", "text/javascript; charset=utf-8", include_bytes!("../app/langue.js")),
    ("/langues/en.json", "application/json; charset=utf-8", include_bytes!("../app/langues/en.json")),
    ("/langues/de.json", "application/json; charset=utf-8", include_bytes!("../app/langues/de.json")),
    ("/langues/es.json", "application/json; charset=utf-8", include_bytes!("../app/langues/es.json")),
    ("/blueprint.js", "text/javascript; charset=utf-8", include_bytes!("page/blueprint.js")),
    ("/guide.js", "text/javascript; charset=utf-8", include_bytes!("page/guide.js")),
    ("/presets.js", "text/javascript; charset=utf-8", include_bytes!("page/presets.js")),
    ("/joysticks.js", "text/javascript; charset=utf-8", include_bytes!("page/joysticks.js")),
    ("/icone.svg", "image/svg+xml", include_bytes!("page/icone.svg")),
    ("/electrolize.ttf", "font/ttf", include_bytes!("page/Electrolize-Regular.ttf")),
];
const MAX: usize = 8 << 20;

pub async fn servir(l: TcpListener, p: Arc<Partage>) {
    loop {
        match l.accept().await {
            Ok((s, _)) => {
                let p = p.clone();
                tokio::spawn(async move {
                    let _ = client(s, p).await;
                });
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
        }
    }
}

fn catalogue() -> String {
    json!({
        "signaux": CATALOGUE.iter().map(|c| json!([c.0, c.1, c.2])).collect::<Vec<_>>(),
        "anims": ANIMS, "zones": ZONES, "pages": PAGES, "touches": TOUCHES, "marques": *MARQUES, "roles": ROLES, "genres": GENRES, "modeles": *MODELES, "version": env!("CARGO_PKG_VERSION"),
        "positions": (0u8..20).map(position).collect::<Vec<_>>(),
    })
    .to_string()
}

async fn repondre(s: &mut TcpStream, code: &str, typ: &str, corps: impl AsRef<[u8]>) -> io::Result<()> {
    let corps = corps.as_ref();
    let e = format!(
        "HTTP/1.1 {code}\r\nContent-Type: {typ}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Frame-Options: DENY\r\nConnection: close\r\n\r\n",
        corps.len()
    );
    s.write_all(e.as_bytes()).await?;
    s.write_all(corps).await
}

async fn requete(s: &mut TcpStream) -> io::Result<Option<(String, String, Vec<u8>)>> {
    let mut b = Vec::new();
    let mut t = [0u8; 8192];
    let fin = loop {
        if let Some(i) = b.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        let n = s.read(&mut t).await?;
        if n == 0 || b.len() > 32_768 {
            return Ok(None);
        }
        b.extend(&t[..n]);
    };
    let tete = String::from_utf8_lossy(&b[..fin]).into_owned();
    let taille = tete
        .lines()
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0);
    if taille > MAX {
        return Ok(None);
    }
    let mut corps = b[fin + 4..].to_vec();
    while corps.len() < taille {
        let n = s.read(&mut t).await?;
        if n == 0 {
            return Ok(None);
        }
        corps.extend(&t[..n]);
    }
    let l = tete.lines().next().unwrap_or("").to_owned();
    Ok(Some((l, tete, corps)))
}

async fn client(mut s: TcpStream, p: Arc<Partage>) -> io::Result<()> {
    let r = tokio::time::timeout(Duration::from_secs(5), requete(&mut s)).await;
    let Ok(Ok(Some((ligne, tete, corps)))) = r else { return Ok(()) };
    let a = |n: &str| {
        tete.lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.eq_ignore_ascii_case(n))
            .map(|(_, v)| v.trim().to_owned())
    };
    // Un autre site ouvert dans le navigateur ne doit pas pouvoir nous parler.
    let hote = a("host").unwrap_or_default();
    if hote != format!("127.0.0.1:{}", p.port) && hote != format!("localhost:{}", p.port) {
        return repondre(&mut s, "403 Forbidden", "text/plain; charset=utf-8", "hôte refusé").await;
    }
    let mut m = ligne.split(' ');
    let (verbe, chemin) = (m.next().unwrap_or(""), m.next().unwrap_or(""));
    if verbe != "GET" && a("x-starled").is_none() {
        return repondre(&mut s, "403 Forbidden", "text/plain; charset=utf-8", "origine refusée").await;
    }
    const J: &str = "application/json";
    match (verbe, chemin) {
        ("GET", "/qui") => repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "starled").await,
        ("GET", "/catalogue") => repondre(&mut s, "200 OK", J, catalogue()).await,
        ("GET", "/defaut") => {
            repondre(&mut s, "200 OK", J, serde_json::to_string(&Config::defaut())?).await
        }
        ("GET", "/config") => {
            let (tx, rx) = oneshot::channel();
            let _ = p.ordres.send(Ordre::Lire(tx));
            repondre(&mut s, "200 OK", J, rx.await.unwrap_or_default()).await
        }
        ("GET", "/etat") => {
            let (tx, rx) = oneshot::channel();
            let _ = p.ordres.send(Ordre::Etat(tx));
            repondre(&mut s, "200 OK", J, rx.await.unwrap_or_default()).await
        }
        ("POST", "/virtuel") => {
            let _ = p.ordres.send(Ordre::VirtuelVu);
            repondre(&mut s, "200 OK", "text/plain", "ok").await
        }
        ("PUT", "/virtuel") => {
            let (tx, rx) = oneshot::channel();
            let r = match serde_json::from_slice(&corps) {
                Ok(v) => {
                    let _ = p.ordres.send(Ordre::Virtuel(v, tx));
                    rx.await.unwrap_or(Err("outil arrêté".into()))
                }
                Err(e) => Err(e.to_string()),
            };
            let (c, t) = r.map_or_else(|e| ("400 Bad Request", e), |_| ("200 OK", "ok".into()));
            repondre(&mut s, c, "text/plain; charset=utf-8", t).await
        }
        ("POST", "/autoriser") => {
            // Bloque jusqu'à la réponse du joueur à la demande du système.
            let r = tokio::task::spawn_blocking(crate::systeme::autoriser).await.unwrap_or(Err("échec".into()));
            let (c, t) = r.map_or_else(|e| ("400 Bad Request", e), |_| ("200 OK", "ok".into()));
            repondre(&mut s, c, "text/plain; charset=utf-8", t).await
        }
        ("PUT", "/phrase" | "/usine") => {
            let (tx, rx) = oneshot::channel();
            let t = String::from_utf8_lossy(&corps).trim().to_owned();
            let _ = p.ordres.send(if chemin == "/usine" { Ordre::Usine(t == "oui", tx) } else { Ordre::Phrase(t, tx) });
            match rx.await.unwrap_or(Err("outil arrêté".into())) {
                Ok(()) => repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await,
                Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e).await,
            }
        }
        ("GET", "/flux") => {
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n").await?;
            let mut f = p.flux.clone();
            loop {
                let l = format!("data: {}\n\n", *f.borrow_and_update());
                s.write_all(l.as_bytes()).await?;
                tokio::time::sleep(Duration::from_millis(45)).await;
                if f.changed().await.is_err() {
                    return Ok(());
                }
            }
        }
        ("PUT", "/config") => {
            let r = match serde_json::from_slice::<Config>(&corps) {
                Err(e) => Err(e.to_string()),
                Ok(c) => {
                    let (tx, rx) = oneshot::channel();
                    let _ = p.ordres.send(Ordre::Ecrire(Box::new(c), tx));
                    rx.await.unwrap_or(Err("outil arrêté".into()))
                }
            };
            match r {
                Ok(()) => repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await,
                Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", &e).await,
            }
        }
        ("POST", "/essai") => match serde_json::from_slice(&corps) {
            Ok(r) => {
                let _ = p.ordres.send(Ordre::Essai(r));
                repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await
            }
            Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e.to_string()).await,
        },
        ("POST", "/etape") => match serde_json::from_slice(&corps) {
            Ok(e) => {
                let _ = p.ordres.send(Ordre::Etape(e));
                repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await
            }
            Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e.to_string()).await,
        },
        ("POST", "/convertir") => match serde_json::from_slice(&corps) {
            Ok(r) => {
                let (tx, rx) = oneshot::channel();
                let _ = p.ordres.send(Ordre::Convertir(r, tx));
                repondre(&mut s, "200 OK", J, rx.await.unwrap_or_default()).await
            }
            Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e.to_string()).await,
        },
        ("POST", "/simu") => match serde_json::from_slice(&corps) {
            Ok(x) => {
                let _ = p.ordres.send(Ordre::Simu(x));
                repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await
            }
            Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e.to_string()).await,
        },
        ("POST", "/evt") => {
            let _ = p.ordres.send(Ordre::Evt(String::from_utf8_lossy(&corps).into_owned()));
            repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await
        }
        ("POST", "/suivre") => match serde_json::from_slice(&corps) {
            Ok(x) => {
                let _ = p.ordres.send(Ordre::Suivre(x));
                repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await
            }
            Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e.to_string()).await,
        },
        ("POST", "/lancer") => match serde_json::from_slice(&corps) {
            Ok((b, n)) => {
                let _ = p.ordres.send(Ordre::Lancer(b, n));
                repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await
            }
            Err(e) => repondre(&mut s, "400 Bad Request", "text/plain; charset=utf-8", e.to_string()).await,
        },
        ("POST", "/quitter") => {
            let r = repondre(&mut s, "200 OK", "text/plain; charset=utf-8", "ok").await;
            let _ = p.ordres.send(Ordre::Quitter);
            r
        }
        ("GET", c) if FICHIERS.iter().any(|f| f.0 == c) => {
            let f = FICHIERS.iter().find(|f| f.0 == c).expect("trouvé");
            repondre(&mut s, "200 OK", f.1, f.2).await
        }
        _ => repondre(&mut s, "404 Not Found", "text/plain; charset=utf-8", "introuvable").await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Un effet, un signal ou un bloc ajouté doit l'être aussi dans app/langues/*.json.
    #[test]
    fn catalogue_traduit() {
        let c: Value = serde_json::from_str(&catalogue()).unwrap();
        let s = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        let mut l: Vec<String> = Vec::new();
        for (k, i) in [("signaux", 2), ("anims", 1), ("zones", 1), ("roles", 1)] {
            l.extend(c[k].as_array().unwrap().iter().map(|x| s(&x[i])));
        }
        l.extend(PAGES.iter().map(|p| p.to_string()));
        for m in c["marques"].as_array().unwrap() {
            l.extend([s(&m["nom"]), s(&m["esprit"])]);
        }
        for g in c["genres"].as_array().unwrap() {
            l.extend(["famille", "nom", "aide"].map(|k| s(&g[k])));
            for r in g["reglages"].as_array().unwrap() {
                l.push(s(&r[1]));
                if let Some(x) = r[2].as_str().unwrap().strip_prefix("choix:") {
                    l.extend(x.split('|').map(|x| x[1..].split_once('=').map_or("", |y| y.1).to_owned()));
                }
            }
            l.extend(["entrees", "sorties"].iter().flat_map(|k| g[*k].as_array().unwrap()).map(|r| s(&r[1])));
        }
        l.extend(MODELES.iter().map(|m| m.nom.clone()));
        l.extend(Config::defaut().regles.into_iter().map(|r| r.nom));
        for f in FICHIERS.iter().filter(|f| f.0.starts_with("/langues/")) {
            let d: Value = serde_json::from_slice(f.2).unwrap();
            let manque: Vec<_> = l.iter().filter(|x| x.chars().any(char::is_alphabetic) && d.get(x.as_str()).is_none()).collect();
            assert!(manque.is_empty(), "{} : {manque:?}", f.0);
        }
    }
}
