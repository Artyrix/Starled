//! Lance le vrai programme face au faux serveur de jeu du SDK officiel.
use sc_telemetry_mock::MockServer;
use sc_telemetry_proto::v1::{
    TelemetryStreamResponse, VehicleAnnunciator, VehicleFrame, VehicleShields, VehicleState,
};
use std::{process::{Command, Stdio}, time::Duration};

fn image(coque: f32, avant: f32, missile: bool) -> TelemetryStreamResponse {
    TelemetryStreamResponse {
        vehicle: Some(VehicleFrame {
            state: Some(VehicleState {
                name: "Gladius".into(),
                health: Some(coque),
                shields: Some(VehicleShields { level: avant, faces: vec![avant, 1.0] }),
                annunciators: Some(VehicleAnnunciator {
                    misl: if missile { 5 } else { 1 },
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    }
}

async fn lancer(phrase: &str, nom: &str) -> (String, String) {
    let jeu = MockServer::builder()
        .passphrase("bonne-phrase")
        .interval(Duration::from_millis(150))
        .frames([image(1.0, 1.0, false), image(1.0, 0.5, false), image(0.8, 0.5, true)])
        .freeze()
        .start()
        .await;
    let f = std::env::temp_dir().join(format!("starled-{nom}-{}", std::process::id()));
    std::fs::write(&f, phrase).unwrap();
    let e = Command::new(env!("CARGO_BIN_EXE_starled"))
        .env("STARLED_ADRESSE", jeu.addr().to_string())
        .env("STARLED_PHRASE_FICHIER", &f)
        .env("STARLED_SANS_LED", "1")
        .env("STARLED_PORT", if nom == "ok" { "18472" } else { "18473" })
        .env("STARLED_CONFIG", f.with_extension("json"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    let _ = Command::new("kill").args(["-INT", &e.id().to_string()]).status();
    let s = tokio::task::spawn_blocking(move || e.wait_with_output().unwrap()).await.unwrap();
    std::fs::remove_file(f).unwrap();
    (String::from_utf8(s.stdout).unwrap(), String::from_utf8(s.stderr).unwrap())
}

#[tokio::test(flavor = "multi_thread")]
async fn suit_les_degats() {
    let (o, e) = lancer("bonne-phrase", "ok").await;
    // L'alerte missile est un état : elle est vérifiée dans les tests du moteur.
    for l in ["Relié au jeu", "À bord : Gladius (coque 100 %)", "Bouclier touché : 50 %",
              "Coque touchée : 80 %"] {
        assert!(o.contains(l), "manque « {l} » dans :\n{o}\n{e}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn mauvaise_phrase() {
    let (_, e) = lancer("mauvaise", "ko").await;
    assert!(e.contains("refuse la phrase secrète"), "{e}");
}
