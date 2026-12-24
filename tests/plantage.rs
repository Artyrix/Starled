//! Un fil qui plante arrête le moteur avec un message, au lieu de laisser les LED figées.
use std::{env, process::Command, thread, time::Duration};

#[test]
fn un_fil_qui_plante_se_voit() {
    if env::var_os("STARLED_PLANTE").is_some() {
        starled::arreter_si_plantage();
        let _ = thread::Builder::new().name("LED gauche".into()).spawn(|| panic!("essai"));
        thread::sleep(Duration::from_secs(10));
        return;
    }
    let r = Command::new(env::current_exe().unwrap()).env("STARLED_PLANTE", "1").args(["--nocapture"]).output().unwrap();
    let e = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(101), "{e}");
    assert!(e.contains("PLANTAGE du moteur") && e.contains("LED gauche") && e.contains("essai"), "{e}");
}
