//! Tout ce que l'outil sait détecter, et sa lecture dans la télémétrie.
use sc_telemetry_proto::v1::{game_event::GameEventType as Ge, TelemetryStreamResponse};
use std::collections::{HashMap, HashSet};

/// genre : 'e' état (dure), 'p' ponctuel (évènement), 'v' valeur de 0 à 1.
pub const CATALOGUE: &[(&str, char, &str)] = &[
    ("toujours", 'e', "Toujours"),
    ("jeu_absent", 'e', "Jeu non relié"),
    ("chargement", 'e', "Écran de chargement"),
    ("menu", 'e', "Menu pause ouvert"),
    ("a_pied", 'e', "À pied"),
    ("eva", 'e', "En EVA"),
    ("a_terre", 'e', "À terre (incapacité)"),
    ("mort", 'e', "Mort"),
    ("armistice", 'e', "Zone d'armistice"),
    ("recherche", 'e', "Recherché (crimestat)"),
    ("oxygene_bas", 'e', "Oxygène bas"),
    ("hors_vaisseau", 'e', "Hors d'un vaisseau (repos)"),
    ("aux_commandes", 'e', "Aux commandes"),
    ("moteur_coupe", 'e', "Vaisseau éteint"),
    ("mode_scm", 'e', "Mode SCM"),
    ("mode_nav", 'e', "Mode NAV"),
    ("mode_furtif", 'e', "Mode furtif"),
    ("mode_en_cours", 'e', "Changement de mode en cours"),
    ("op_combat", 'e', "Siège : combat"),
    ("op_missile", 'e', "Siège : missiles"),
    ("op_scan", 'e', "Siège : scan"),
    ("op_minage", 'e', "Siège : minage"),
    ("op_recup", 'e', "Siège : récupération"),
    ("op_quantum", 'e', "Siège : quantum"),
    ("op_ravitaillement", 'e', "Siège : ravitaillement"),
    ("op_tourelle", 'e', "Siège : tourelle"),
    ("tir", 'e', "Tir des armes"),
    ("tir_minage", 'e', "Gâchette en minage"),
    ("tir_recup", 'e', "Gâchette en récupération"),
    ("en_combat", 'e', "En combat (tir, impact ou missile récent)"),
    ("arme_prete", 'e', "Arme prête à tirer"),
    ("arme_bloquee", 'e', "Arme alimentée mais pas prête (vide, surchauffe…)"),
    ("alerte_missile", 'e', "Missile en approche"),
    ("alerte_impact", 'e', "Alerte impact"),
    ("alerte_proximite", 'e', "Alerte proximité"),
    ("bouclier_coupe", 'e', "Boucliers coupés"),
    ("coque_critique", 'e', "Coque sous 25 %"),
    ("autodestruction", 'e', "Autodestruction armée"),
    ("boost", 'e', "Boost"),
    ("boost_critique", 'e', "Réserve de boost vide"),
    ("train_sorti", 'e', "Train sorti"),
    ("train_bouge", 'e', "Train en mouvement"),
    ("vtol", 'e', "VTOL sorti"),
    ("pose", 'e', "Vaisseau posé"),
    ("feux", 'e', "Phares allumés"),
    ("decouple", 'e', "Mode découplé"),
    ("gsafe_coupe", 'e', "G-Safe coupé"),
    ("croisiere", 'e', "Régulateur de vitesse"),
    ("cardans_bloques", 'e', "Cardans verrouillés"),
    ("decrochage", 'e', "Décrochage"),
    ("carburant_bas", 'e', "Hydrogène sous 15 %"),
    ("qt_alignement", 'e', "Quantum : calibration"),
    ("qt_voyage", 'e', "Quantum : voyage"),
    ("qt_recharge", 'e', "Quantum : refroidissement"),
    ("bouton", 'e', "Un bouton du joystick est appuyé"),
    ("perso1", 'e', "Bouton perso 1"),
    ("perso2", 'e', "Bouton perso 2"),
    ("perso3", 'e', "Bouton perso 3"),
    ("perso4", 'e', "Bouton perso 4"),
    ("degat_bouclier", 'p', "Bouclier touché"),
    ("degat_coque", 'p', "Coque touchée"),
    ("leurre", 'p', "Leurre largué"),
    ("brouilleur", 'p', "Brouilleur largué"),
    ("vers_scm", 'p', "Passage en SCM"),
    ("vers_nav", 'p', "Passage en NAV"),
    ("vers_furtif", 'p', "Passage en furtif"),
    ("change_siege", 'p', "Changement de mode du siège"),
    ("change_armes", 'p', "Changement de groupe d'armes"),
    ("monte", 'p', "Prise des commandes"),
    ("descend", 'p', "Quitte les commandes"),
    ("allumage", 'p', "Vaisseau : allumage"),
    ("extinction", 'p', "Vaisseau : extinction"),
    ("bouclier_on", 'p', "Boucliers rallumés"),
    ("bouclier_off", 'p', "Boucliers coupés à l'instant"),
    ("decollage", 'p', "Décollage"),
    ("atterrissage", 'p', "Atterrissage"),
    ("boost_debut", 'p', "Boost : départ"),
    ("cale_quantum", 'p', "Quantum : calibration prête"),
    ("detruit", 'p', "Vaisseau détruit"),
    ("qt_depart", 'p', "Quantum : départ"),
    ("qt_arrivee", 'p', "Quantum : arrivée"),
    ("reapparition", 'p', "Réapparition"),
    ("crime_monte", 'p', "Crimestat en hausse"),
    ("argent_gagne", 'p', "Argent gagné"),
    ("argent_perdu", 'p', "Argent dépensé"),
    ("objectif", 'p', "Objectif de contrat rempli"),
    ("coque", 'v', "Coque"),
    ("bouclier", 'v', "Bouclier (total)"),
    ("bouclier_avant", 'v', "Bouclier avant"),
    ("bouclier_arriere", 'v', "Bouclier arrière"),
    ("bouclier_gauche", 'v', "Bouclier gauche"),
    ("bouclier_droite", 'v', "Bouclier droit"),
    ("hydrogene", 'v', "Hydrogène"),
    ("quantique", 'v', "Carburant quantique"),
    ("reserve_boost", 'v', "Réserve de boost"),
    ("leurres", 'v', "Leurres restants"),
    ("brouilleurs", 'v', "Brouilleurs restants"),
    ("vitesse", 'v', "Vitesse du vaisseau"),
    ("force_g", 'v', "Force G (sur 10 G)"),
    ("qt_charge", 'v', "Quantum : charge"),
    ("qt_calibration", 'v', "Quantum : calibration"),
    ("qt_trajet", 'v', "Quantum : trajet parcouru"),
    ("sante", 'v', "Santé du personnage"),
    ("oxygene", 'v', "Oxygène"),
    ("faim", 'v', "Nourriture"),
    ("soif", 'v', "Hydratation"),
    ("rebours", 'v', "Autodestruction : temps écoulé"),
];

pub fn genre(id: &str) -> Option<char> {
    CATALOGUE.iter().find(|c| c.0 == id).map(|c| c.1)
}

#[derive(Clone, Debug, Default)]
pub struct Signaux {
    pub etats: HashSet<&'static str>,
    pub valeurs: HashMap<&'static str, f32>,
    pub evts: Vec<&'static str>,
    pub vaisseau: String,
    pub classe: String,
    /// Une arme du groupe actif peut tirer.
    pub arme_prete: bool,
    /// Pour chaque arme : dans le groupe actif, alimentée, et pourtant pas prête.
    pub bloquees: Vec<bool>,
    /// Tirs par seconde estimés d'après le nom des armes (la télémétrie ne donne pas la cadence).
    pub cadence: f32,
    pub coeur: f32,
    // Mémoire pour comparer deux trames.
    leurres: u32,
    brouilleurs: u32,
    /// Leurres et brouilleurs au plus haut, par vaisseau : le jeu donne ce qui reste, pas la contenance.
    pleins: HashMap<String, [u32; 2]>,
    preset: Option<u32>,
    mode: i32,
    siege: i32,
    qt: i32,
    qt_total: f64,
    crime: Option<u32>,
    argent: Option<i64>,
    objectifs: Option<(String, u32)>,
    fini: bool,
}

pub fn cadence(nom: &str) -> f32 {
    let n = nom.to_lowercase();
    let a = |m: &[&str]| m.iter().any(|m| n.contains(m));
    if a(&["gatling", "mitrailleuse"]) {
        12.0
    } else if a(&["repeater", "répéteur", "repetiteur"]) {
        8.0
    } else if a(&["scatter", "dispersion"]) {
        1.5
    } else if a(&["cannon", "canon"]) {
        2.5
    } else {
        6.0
    }
}

/// Lit une trame. `av` est l'état précédent, pour en déduire les évènements.
pub fn lire(f: &TelemetryStreamResponse, av: &Signaux) -> Signaux {
    let mut s = Signaux { pleins: av.pleins.clone(), ..Default::default() };
    s.etats.insert("toujours");
    let mut si = |c: bool, id: &'static str| {
        if c {
            s.etats.insert(id);
        }
    };
    let actif = |v: i32| v >= 3; // MINOR_FLASHING à MAJOR_ON

    if let Some(g) = &f.game {
        si(g.state == 2, "chargement");
        si(g.menu_open, "menu");
    }
    let ff = f.force_feedback.as_ref();
    si(ff.is_some_and(|x| x.stick_shaker > 0.1), "decrochage");

    if let Some(a) = &f.actor {
        if let Some(v) = &a.vitals {
            let mut j = |g: &Option<sc_telemetry_proto::v1::Gauge>, id| {
                if let Some(g) = g.as_ref().filter(|g| g.max > 0.0) {
                    s.valeurs.insert(id, (g.current / g.max).clamp(0.0, 1.0));
                }
            };
            j(&v.health, "sante");
            j(&v.oxygen, "oxygene");
            j(&v.hunger, "faim");
            j(&v.thirst, "soif");
            s.coeur = v.heart_rate;
        }
        let bas = s.valeurs.get("oxygene").is_some_and(|o| *o < 0.25);
        if bas {
            s.etats.insert("oxygene_bas");
        }
        if let Some(st) = &a.state {
            let mut si = |c: bool, id: &'static str| {
                if c {
                    s.etats.insert(id);
                }
            };
            si(st.locomotion == 1, "a_pied");
            si(st.locomotion == 2, "eva");
            si(st.crime_stat > 0, "recherche");
            si(st.location.as_ref().is_some_and(|l| l.armistice_zone), "armistice");
            let op = st.operator_mode.unwrap_or(0);
            for (n, id) in [
                (3, "op_combat"), (4, "op_tourelle"), (5, "op_missile"), (6, "op_scan"),
                (7, "op_minage"), (8, "op_quantum"), (9, "op_ravitaillement"), (11, "op_recup"),
            ] {
                si(op == n, id);
            }
            s.siege = op;
            if av.siege > 0 && op > 0 && av.siege != op {
                s.evts.push("change_siege");
            }
            s.crime = Some(st.crime_stat);
            if av.crime.is_some_and(|c| st.crime_stat > c) {
                s.evts.push("crime_monte");
            }
            s.argent = Some(st.uec_balance);
            // 0 = solde pas encore reçu : pas un vrai mouvement.
            if let Some(x) = av.argent.filter(|x| *x > 0 && st.uec_balance > 0) {
                if st.uec_balance > x {
                    s.evts.push("argent_gagne");
                } else if st.uec_balance < x {
                    s.evts.push("argent_perdu");
                }
            }
            s.objectifs = av.objectifs.clone();
            match st.tracked_contract.as_ref().map(|c| c.details.as_ref()) {
                None => s.objectifs = None,
                Some(Some(d)) => {
                    let n = (d.title.clone(), d.objectives_completed);
                    if av.objectifs.as_ref().is_some_and(|o| o.0 == n.0 && n.1 > o.1) {
                        s.evts.push("objectif");
                    }
                    s.objectifs = Some(n);
                }
                _ => {}
            }
        }
    }

    // Mort et incapacité : évènements, donc à retenir jusqu'à la réapparition.
    for id in ["mort", "a_terre"] {
        if av.etats.contains(id) {
            s.etats.insert(id);
        }
    }
    for e in f.events.iter().flat_map(|e| &e.events) {
        match Ge::try_from(e.r#type) {
            Ok(Ge::ActorDead) => {
                s.etats.remove("a_terre");
                s.etats.insert("mort");
            }
            Ok(Ge::ActorDowned) => {
                s.etats.insert("a_terre");
            }
            Ok(Ge::ActorSpawn | Ge::ActorRespawn) => {
                s.etats.remove("mort");
                s.etats.remove("a_terre");
                s.evts.push("reapparition");
            }
            _ => {}
        }
    }
    // Relevé sur place : la santé remonte sans réapparition.
    if s.valeurs.get("sante").is_some_and(|x| *x > 0.3) {
        s.etats.remove("a_terre");
    }

    if let Some(w) = &f.weapons {
        let armes: Vec<_> = w.weapons.iter().filter(|a| a.contained_in_preset).collect();
        s.arme_prete = armes.iter().any(|a| a.ready_to_fire);
        s.bloquees = w.weapons.iter().map(|a| a.contained_in_preset && a.is_powered && !a.ready_to_fire).collect();
        s.cadence = armes.iter().map(|a| cadence(&a.name)).fold(0.0, f32::max);
        if w.settings.as_ref().is_some_and(|x| x.gimbals_locked) {
            s.etats.insert("cardans_bloques");
        }
        for c in &w.countermeasures {
            match c.r#type {
                1 => s.leurres += c.amount,
                2 => s.brouilleurs += c.amount,
                _ => {}
            }
        }
        s.preset = Some(w.preset_index);
        if av.preset.is_some_and(|p| p != w.preset_index) {
            s.evts.push("change_armes");
        }
    }

    let Some(v) = f.vehicle.as_ref().and_then(|v| v.state.as_ref()) else {
        if av.etats.contains("aux_commandes") {
            s.evts.push("descend");
        }
        s.vaisseau = av.vaisseau.clone();
        s.classe = av.classe.clone();
        s.fini = true;
        return s;
    };
    s.vaisseau = v.name.clone();
    s.classe = v.class_name.clone();
    if f.weapons.is_some() {
        let reste = [s.leurres, s.brouilleurs];
        let plein = s.pleins.entry(s.classe.clone()).or_default();
        for (i, id) in ["leurres", "brouilleurs"].into_iter().enumerate() {
            plein[i] = plein[i].max(reste[i]);
            if plein[i] > 0 {
                s.valeurs.insert(id, reste[i] as f32 / plein[i] as f32);
            }
        }
    }
    let meme = av.etats.contains("aux_commandes") && !av.fini && av.classe == s.classe;
    if !meme {
        s.evts.push("monte");
    }
    if meme {
        if s.leurres < av.leurres {
            s.evts.push("leurre");
        }
        if s.brouilleurs < av.brouilleurs {
            s.evts.push("brouilleur");
        }
    }

    let mut e: Vec<&'static str> = vec!["aux_commandes"];
    let mut si = |c: bool, id: &'static str| {
        if c {
            e.push(id);
        }
    };
    let p = v.power.as_ref();
    let allume = p.is_none_or(|p| p.powerplants);
    let bouclier = p.is_none_or(|p| p.shield_generators);
    si(!allume, "moteur_coupe");
    si(!bouclier && allume, "bouclier_coupe");
    si(v.lights_enabled, "feux");
    if let Some(a) = &v.annunciators {
        si(actif(a.misl), "alerte_missile");
        si(actif(a.hit), "alerte_impact");
        si(actif(a.prox), "alerte_proximite");
    }
    if let Some(m) = &v.master_mode {
        si(m.mode == 1, "mode_nav");
        si(m.mode == 2, "mode_scm");
        si(m.mode == 3, "mode_furtif");
        si(!m.spooled && m.mode > 0, "mode_en_cours");
        s.mode = m.mode;
        if meme && av.mode > 0 && av.mode != m.mode {
            s.evts.extend(match m.mode {
                1 => Some("vers_nav"),
                2 => Some("vers_scm"),
                3 => Some("vers_furtif"),
                _ => None,
            });
        }
    }
    if let Some(fl) = &v.flight {
        if let Some(x) = &fl.state {
            let train = x.gear.unwrap_or(0);
            si(x.is_landed, "pose");
            si(train == 3, "train_sorti");
            si(train == 2 || train == 4, "train_bouge");
            si(x.vtol == Some(3), "vtol");
        }
        if let Some(x) = &fl.settings {
            // « enabled » = réglage disponible, « active » = en service.
            let off = |a: &Option<sc_telemetry_proto::v1::Availability>| {
                a.as_ref().is_some_and(|a| a.enabled && !a.active)
            };
            si(off(&x.ifcs_coupled), "decouple");
            si(off(&x.ifcs_g_safe), "gsafe_coupe");
            si(x.ifcs_cruise_mode.as_ref().is_some_and(|a| a.active), "croisiere");
        }
        if let Some(x) = &fl.instruments {
            // Racine : le SCM (200 m/s) reste lisible à côté du NAV (1200 m/s).
            s.valeurs.insert("vitesse", (x.speed.abs() / 1200.0).sqrt().min(1.0));
            s.valeurs.insert("hydrogene", x.hydrogen_fuel);
            si(x.hydrogen_fuel < 0.15, "carburant_bas");
            if let Some(q) = x.quantum_fuel {
                s.valeurs.insert("quantique", q);
            }
            if let Some(g) = &x.g_meter {
                s.valeurs.insert("force_g", (g.current.abs() / 10.0).min(1.0));
            }
            if let Some(b) = &x.boost {
                si(b.engaged, "boost");
                si(b.critical, "boost_critique");
                s.valeurs.insert("reserve_boost", b.reserves);
            }
        }
    }
    if let Some(q) = &v.quantum_travel {
        s.qt = q.state;
        si(q.state == 3, "qt_alignement");
        si(q.state == 4, "qt_voyage");
        si(q.state == 5, "qt_recharge");
        s.valeurs.insert("qt_charge", q.spool_ratio);
        s.valeurs.insert("qt_calibration", q.calibration_ratio);
        if q.state == 4 {
            let r = q.remaining_distance_m.unwrap_or(0.0);
            s.qt_total = av.qt_total.max(r);
            if s.qt_total > 0.0 {
                s.valeurs.insert("qt_trajet", (1.0 - r / s.qt_total) as f32);
            }
        }
        if meme && av.qt != 4 && s.qt == 4 {
            s.evts.push("qt_depart");
        }
        if meme && av.qt == 4 && s.qt != 4 {
            s.evts.push("qt_arrivee");
        }
    }
    if let Some(c) = v.health {
        si(c < 0.25, "coque_critique");
        s.valeurs.insert("coque", c);
        if meme && av.valeurs.get("coque").is_some_and(|x| x - c > 0.0005) {
            s.evts.push("degat_coque");
        }
    }
    if let Some(b) = &v.shields {
        let f = match b.faces[..] {
            [av, ar, g, d, ..] => [av, ar, g, d],
            [av, ar] => [av, ar, (av + ar) / 2.0, (av + ar) / 2.0],
            [x] => [x; 4],
            _ => [b.level; 4],
        };
        let ids = ["bouclier_avant", "bouclier_arriere", "bouclier_gauche", "bouclier_droite"];
        let baisse = ids.iter().zip(f).any(|(i, y)| av.valeurs.get(i).is_some_and(|x| x - y > 0.01));
        s.valeurs.extend(ids.into_iter().zip(f));
        s.valeurs.insert("bouclier", b.level);
        // Couper les boucliers fait aussi baisser leur niveau : pas un impact.
        if meme && baisse && bouclier && allume && !av.etats.contains("bouclier_coupe") && !av.etats.contains("moteur_coupe") {
            s.evts.push("degat_bouclier");
        }
    }
    s.etats.extend(e);
    if meme {
        // (état, évènement quand il apparaît, évènement quand il disparaît)
        for (id, debut, fin) in [
            ("moteur_coupe", "extinction", "allumage"),
            ("bouclier_coupe", "bouclier_off", if allume { "bouclier_on" } else { "" }),
            ("pose", "atterrissage", "decollage"),
            ("boost", "boost_debut", ""),
        ] {
            let ev = match (av.etats.contains(id), s.etats.contains(id)) {
                (false, true) => debut,
                (true, false) => fin,
                _ => "",
            };
            if !ev.is_empty() {
                s.evts.push(ev);
            }
        }
        let cal = |x: &Signaux| {
            x.etats.contains("qt_alignement") && x.valeurs.get("qt_calibration").is_some_and(|c| *c >= 0.999)
        };
        if cal(&s) && !cal(av) {
            s.evts.push("cale_quantum");
        }
    }
    if s.etats.contains("alerte_impact") && !av.etats.contains("alerte_impact")
        && meme && !s.evts.contains(&"degat_coque") && !s.evts.contains(&"degat_bouclier")
    {
        s.evts.push("degat_bouclier");
    }
    s
}
