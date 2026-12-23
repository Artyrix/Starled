//! Suit Game.log pour savoir quand un vaisseau est détruit (absent de la télémétrie).
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;

/// (classe du vaisseau, autodestruction ?)
pub fn destruction(l: &str) -> Option<(String, bool)> {
    let r = l.split_once("<Vehicle Destroyed>")?.1;
    let classe = r.split_once("class '")?.1.split_once('\'')?.0;
    Some((classe.to_owned(), r.contains("reason [SelfDestruct]")))
}

/// `jeu` peut changer en route, depuis les réglages.
pub fn boucle(jeu: Arc<Mutex<PathBuf>>, tx: UnboundedSender<(String, bool)>) {
    let mut p = jeu.lock().unwrap().join("Game.log");
    let mut pos = fs::metadata(&p).map_or(0, |m| m.len()); // ignore le passé
    let mut reste = Vec::new();
    loop {
        thread::sleep(Duration::from_millis(200));
        let q = jeu.lock().unwrap().join("Game.log");
        if q != p {
            p = q;
            pos = fs::metadata(&p).map_or(0, |m| m.len());
            reste.clear();
        }
        let Ok(mut f) = fs::File::open(&p) else { continue };
        let n = f.metadata().map_or(0, |m| m.len());
        if n < pos {
            pos = 0; // nouveau journal
            reste.clear();
        }
        if n == pos || f.seek(SeekFrom::Start(pos)).is_err() {
            continue;
        }
        let mut b = Vec::new();
        if let Ok(k) = f.take(4 << 20).read_to_end(&mut b) {
            pos += k as u64;
            reste.extend(b);
        }
        while let Some(i) = reste.iter().position(|c| *c == b'\n') {
            let l: Vec<u8> = reste.drain(..=i).collect();
            if let Some(d) = destruction(&String::from_utf8_lossy(&l)) {
                if tx.send(d).is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ligne_reelle() {
        let l = "<2026> [Notice] <Vehicle Destroyed> Vehicle 'CRUS_Spirit_C1_99' [99] class 'CRUS_Spirit_C1' (owner player [1], driver [0]) destroyed: reason [SelfDestruct] level [0] -> [2]";
        assert_eq!(super::destruction(l), Some(("CRUS_Spirit_C1".into(), true)));
        assert_eq!(super::destruction("rien"), None);
    }
}
