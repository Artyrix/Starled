pub mod anim;
pub mod blueprint;
pub mod config;
pub mod entrees;
pub mod journal;
pub mod moteur;
pub mod palette;
pub mod signaux;
pub mod simu;
pub mod systeme;
pub mod usb;
pub mod virtuel;
pub mod web;

/// Un fil qui plante laisserait les LED figées sans rien dire : on écrit la cause et on s'arrête,
/// l'application relance le moteur et prévient le joueur.
pub fn arreter_si_plantage() {
    std::panic::set_hook(Box::new(|p| {
        use std::io::Write;
        let fil = std::thread::current().name().unwrap_or("sans nom").to_owned();
        let _ = writeln!(std::io::stderr(), "PLANTAGE du moteur {} (fil {fil}) : {}", env!("CARGO_PKG_VERSION"), p.to_string().replace('\n', " "));
        std::process::exit(101);
    }));
}
