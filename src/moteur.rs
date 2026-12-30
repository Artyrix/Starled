//! Applique les règles : quel effet est actif, et la couleur finale de chaque LED.
use crate::{
    anim::{self, Ctx},
    blueprint::{essai_valeur, Couche, EnCours, Marche, Monde, Pose},
    config::{condition, leds, Condition, Animation, Config, Cotes, Etape, Regle},
    palette::{self, Couleur, Palette},
    entrees::{led_du_bouton, Bouton, Geste, CRANS},
    signaux::{genre, Signaux},
    usb::{Cote, Image, Rgb},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    time::{Duration, Instant},
};

const ESSAI: Duration = Duration::from_secs(4);
/// Une arme lente n'est pas « prête » entre deux coups : il faut que ça dure.
const BLOCAGE: Duration = Duration::from_millis(2500);
/// Sans tir, impact ni missile pendant ce temps, le combat est fini.
const COMBAT: Duration = Duration::from_secs(10);
const COTES: [Cote; 2] = [Cote::Gauche, Cote::Droite];

pub struct Moteur {
    pub cfg: Config,
    pub s: Signaux,
    pub relie: bool,
    /// Début de chaque état actif, ou dernier instant de chaque évènement.
    debut: HashMap<&'static str, Instant>,
    boutons: HashMap<Bouton, Instant>,
    axes: HashMap<(Cote, u8), f32>,
    autodestruction: Option<Instant>,
    appui_compte: bool,
    derniere_arme_prete: Option<Instant>,
    /// Depuis quand chaque arme du groupe est alimentée sans être prête.
    bloquees: Vec<Option<Instant>>,
    combat: Option<Instant>,
    aux_commandes_vu: Option<Instant>,
    essai: Option<Essai>,
    /// Début de l'essai en continu d'un blueprint.
    test: Option<Instant>,
    /// Étape en cours de dessin dans l'éditeur, à renouveler.
    apercu: Option<(Etape, Instant)>,
    /// Par effet : déclenchement, dernier calcul, tours accomplis.
    phases: HashMap<(usize, u32), (Instant, Instant, f32)>,
    /// Effets à conditions : déclenchement examiné, et début si les conditions étaient réunies.
    conditions: HashMap<usize, (Instant, Option<Instant>)>,
    pub effets: EnCours,
    /// Mémoire de chaque blueprint, par identifiant.
    marches: HashMap<String, Marche>,
    /// Blueprint ouvert dans l'éditeur, à renouveler.
    suivi: Option<(Suivi, Instant)>,
    /// Ce que l'éditeur affiche sur les blocs et les fils.
    pub observation: serde_json::Value,
    /// Page de test : le jeu est simulé.
    pub simu: bool,
    pub tir_force: bool,
}

struct Essai {
    regle: Regle,
    debut: Instant,
    /// En boucle et seul sur les sticks ; la page le renouvelle.
    continu: bool,
    vu: Instant,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Suivi {
    pub id: String,
    /// Ne montrer que lui sur les sticks.
    pub seul: bool,
    /// Faire vivre les blocs sans le jeu.
    pub test: bool,
    /// Valeurs imposées aux blocs « Jeu », le temps d'un essai.
    pub forces: HashMap<u32, f32>,
}

impl Moteur {
    pub fn new(cfg: Config) -> Self {
        Self {
            cfg,
            s: Signaux::default(),
            relie: false,
            debut: HashMap::new(),
            boutons: HashMap::new(),
            axes: HashMap::new(),
            autodestruction: None,
            appui_compte: false,
            derniere_arme_prete: None,
            bloquees: Vec::new(),
            combat: None,
            aux_commandes_vu: None,
            essai: None,
            test: None,
            apercu: None,
            phases: HashMap::new(),
            conditions: HashMap::new(),
            effets: EnCours::default(),
            marches: HashMap::new(),
            suivi: None,
            observation: serde_json::Value::Null,
            simu: false,
            tir_force: false,
        }
    }

    /// Nouvelle trame (ou rien si le jeu n'est plus relié). Renvoie les évènements.
    pub fn trame(&mut self, s: Option<Signaux>, t: Instant) -> Vec<&'static str> {
        self.relie = s.is_some();
        self.s = s.unwrap_or_default();
        if self.s.arme_prete {
            self.derniere_arme_prete = Some(t);
        }
        self.bloquees.resize(self.s.bloquees.len(), None);
        for (d, b) in self.bloquees.iter_mut().zip(&self.s.bloquees) {
            *d = if *b { d.or(Some(t)) } else { None };
        }
        if self.s.etats.contains("aux_commandes") {
            self.aux_commandes_vu = Some(t);
        }
        let e = std::mem::take(&mut self.s.evts);
        for x in &e {
            self.debut.insert(x, t);
        }
        if e.contains(&"monte") || !self.relie {
            self.autodestruction = None;
        }
        e
    }

    /// Un geste sur un joystick. Vrai s'il a changé de preset.
    pub fn geste(&mut self, cote: Cote, g: Geste, t: Instant) -> bool {
        match g {
            Geste::Bouton(n, oui) => self.bouton((cote, n), oui, t),
            Geste::Deja(n) => self.bouton((cote, n), true, t),
            Geste::Axe(a, v) => { self.axes.insert((cote, a), v); }
            Geste::Parti => {
                self.boutons.retain(|b, _| b.0 != cote);
                self.axes.retain(|a, _| a.0 != cote);
            }
        }
        let b = match g {
            Geste::Bouton(n, true) => (cote, n),
            // Au branchement, le sélecteur dit où il en est ; les autres boutons ne comptent pas.
            Geste::Deja(n) if CRANS.contains(&n) => (cote, n),
            _ => return false,
        };
        self.cfg.preset_du_bouton(b).is_some_and(|id| self.cfg.utiliser(&id))
    }

    pub fn bouton(&mut self, b: Bouton, appuye: bool, t: Instant) {
        if appuye {
            self.boutons.insert(b, t);
        } else {
            self.boutons.remove(&b);
        }
    }

    /// Position de chaque axe, « cote:axe », pour la page.
    pub fn axes_json(&self) -> BTreeMap<String, f32> {
        self.axes.iter().map(|((c, a), v)| (format!("{}:{a}", c.nom()), *v)).collect()
    }

    /// Un vaisseau vient d'exploser : est-ce le mien ? Le journal cite aussi ceux des autres.
    pub fn destruction(&mut self, classe: &str, auto: bool, t: Instant) -> bool {
        let recent = self
            .aux_commandes_vu
            .is_some_and(|v| t.duration_since(v) < Duration::from_secs(5));
        let mien = !classe.is_empty()
            && self.s.classe == classe
            && (recent || (auto && self.autodestruction.is_some()));
        if mien {
            self.debut.insert("detruit", t);
            self.autodestruction = None;
        }
        mien
    }

    /// Entre dans la simulation ou en sort, en repartant de zéro.
    pub fn simuler(&mut self, oui: bool) {
        if self.simu != oui {
            let cfg = self.cfg.clone();
            let boutons = std::mem::take(&mut self.boutons);
            let axes = std::mem::take(&mut self.axes);
            let suivi = self.suivi.take();
            *self = Self { simu: oui, boutons, axes, suivi, ..Self::new(cfg) };
        }
    }

    pub fn armer(&mut self, oui: bool, t: Instant) {
        if oui != self.autodestruction.is_some() {
            self.autodestruction = oui.then_some(t);
        }
    }

    pub fn evenement(&mut self, id: &'static str, t: Instant) {
        self.debut.insert(id, t);
    }

    /// En test, le compte à rebours est raccourci.
    pub fn rebours_s(&self) -> f32 {
        if self.simu { 10.0 } else { self.cfg.autodestruction_s }
    }

    pub fn essayer(&mut self, r: Regle, t: Instant) {
        self.essai = Some(Essai { regle: r, debut: t, continu: false, vu: t });
    }

    /// Essai en boucle. Rappelé à chaque modification : l'effet change sans repartir de zéro.
    pub fn essayer_en_continu(&mut self, r: Regle, t: Instant) {
        match &mut self.essai {
            Some(e) if e.continu => {
                if e.regle.anim != r.anim || e.regle.quand != r.quand {
                    e.debut = t;
                }
                e.regle = r;
                e.vu = t;
            }
            _ => self.essai = Some(Essai { regle: r, debut: t, continu: true, vu: t }),
        }
    }

    /// Un essai cache le jeu en ce moment.
    pub fn en_test(&self) -> bool {
        self.test.is_some() || self.essai.as_ref().is_some_and(|e| e.continu)
    }

    /// Constructeur dont on utilise les couleurs : celui du vaisseau (ou du dernier piloté).
    pub fn marque(&self) -> &str {
        if self.cfg.constructeur != "auto" {
            return &self.cfg.constructeur;
        }
        palette::code(&self.s.classe).unwrap_or("RSI")
    }

    /// « Signature » et « mise en route » deviennent l'animation de la marque du vaisseau.
    pub fn resoudre(&self, mut r: Regle) -> Regle {
        if !matches!(r.anim.as_str(), "signature" | "entree") {
            return r;
        }
        let code = self.marque();
        if let Some(m) = palette::MARQUES.iter().find(|m| m.code == code) {
            if r.anim == "entree" {
                r.anim = m.entree.clone();
            } else {
                r.anim = m.signature.clone();
                r.vitesse = m.rythme * if r.vitesse > 0.0 { r.vitesse } else { 1.0 };
            }
        }
        r
    }

    fn hz(&self, r: &Regle, v: f32) -> f32 {
        let hz = match r.vitesse {
            v if v > 0.0 => v,
            _ if r.anim == "coeur" && self.s.coeur > 20.0 => (self.s.coeur / 60.0).min(4.0),
            _ if r.quand == "tir" && self.s.cadence > 0.0 => self.s.cadence,
            _ if r.quand == "tir" => 8.0,
            _ => 1.0,
        };
        // Une animation répétée qui suit une valeur accélère avec elle.
        if r.valeur.is_empty() || r.anim.starts_with("perso:") { hz } else { hz * (0.3 + 2.7 * v) }
    }

    pub fn suivre(&mut self, s: Option<Suivi>, t: Instant) {
        self.test = s.as_ref().filter(|s| s.test).map(|_| self.test.unwrap_or(t));
        self.suivi = s.map(|s| (s, t));
    }

    /// Bouton « Lancer » d'un bloc.
    pub fn declencher(&mut self, bp: &str, noeud: u32, sortie: String) {
        if let Some(m) = self.marches.get_mut(bp) {
            m.declencher(noeud, sortie);
        }
    }

    /// Oublie variables, attentes et répétitions d'un blueprint.
    pub fn relancer(&mut self, bp: &str) {
        self.marches.remove(bp);
    }

    /// Fait avancer les blueprints ; rend leur priorité et ce qu'ils peignent.
    fn blueprints(&mut self, t: Instant, etats: &HashSet<&'static str>, palette: &Palette) -> Vec<(i32, usize, Vec<Couche>)> {
        self.suivi.take_if(|(_, d)| t.duration_since(*d) > Duration::from_secs(4));
        if self.suivi.is_none() {
            self.test = None;
        }
        let mut marches = std::mem::take(&mut self.marches);
        marches.retain(|id, _| self.cfg.blueprints.iter().any(|b| b.id == *id));
        let monde = Monde {
            t, etats, palette,
            valeurs: &self.s.valeurs,
            debut: &self.debut,
            boutons: &self.boutons,
            axes: &self.axes,
            effets: &self.effets,
            coeur: self.s.coeur,
            cadence: self.s.cadence,
            marque: self.marque(),
            classe: &self.s.classe,
            test: None,
        };
        let mut l = Vec::new();
        let mut vu = serde_json::Value::Null;
        for (k, b) in self.cfg.blueprints.iter().enumerate() {
            let suivi = self.suivi.as_ref().map(|s| &s.0).filter(|s| s.id == b.id);
            if !b.actif && suivi.is_none() {
                marches.remove(&b.id);
                continue;
            }
            let m = marches.entry(b.id.clone()).or_default();
            let monde = Monde { test: suivi.and(self.test).map(|d| t.duration_since(d).as_secs_f32()), ..monde };
            m.forces = suivi.map(|s| s.forces.clone()).unwrap_or_default();
            let c = m.avancer(b, &monde);
            if suivi.is_some() {
                vu = m.observer(b, &monde);
            }
            // Un blueprint coupé qu'on regarde tourne, mais n'allume rien par-dessus le jeu.
            if b.actif || suivi.is_some_and(|s| s.seul) {
                l.push((b.priorite, k, c));
            }
        }
        self.observation = vu;
        self.marches = marches;
        l.sort_by_key(|x| x.0);
        l
    }

    fn peindre_couche(&mut self, toile: &mut [[[f32; 3]; 20]; 2], palette: &Palette, k: usize, c: Couche, t: Instant) {
        match c {
            Couche::Points(p) => {
                for (x, p) in toile.iter_mut().flatten().zip(p.iter().flatten()) {
                    if let Some((c, a)) = p {
                        *x = std::array::from_fn(|j| x[j] + (c[j] - x[j]) * a);
                    }
                }
            }
            Couche::Anim(p) => {
                let Pose { regle, noeud, debut, valeur, opacite } = *p;
                let r = self.resoudre(regle);
                let hz = self.hz(&r, valeur);
                let phase = self.phase((usize::MAX - 1 - k, noeud), debut, t, hz);
                let fond = *toile;
                self.peindre(toile, palette, &r, t.duration_since(debut), phase, valeur);
                for (x, f) in toile.iter_mut().flatten().zip(fond.iter().flatten()) {
                    *x = std::array::from_fn(|j| f[j] + (x[j] - f[j]) * opacite);
                }
            }
        }
    }

    fn phase(&mut self, k: (usize, u32), debut: Instant, t: Instant, hz: f32) -> f32 {
        let e = self.phases.entry(k).or_insert((debut, debut, 0.0));
        if e.0 != debut {
            *e = (debut, debut, 0.0);
        }
        e.2 += t.duration_since(e.1).as_secs_f32() * hz;
        e.1 = t;
        e.2
    }

    pub fn arreter_essai(&mut self) {
        self.essai = None;
    }

    pub fn apercu(&mut self, e: Option<Etape>, t: Instant) {
        self.apercu = e.map(|e| (e, t));
    }

    fn tenu(&self, touche: &str) -> Option<Instant> {
        let l = self.cfg.touches.get(touche)?;
        l.iter().filter_map(|b| self.boutons.get(b)).min().copied()
    }

    /// États de la télémétrie, plus ceux déduits des boutons.
    pub fn etats(&mut self, t: Instant) -> HashSet<&'static str> {
        let mut e = self.s.etats.clone();
        e.insert("toujours");
        if !self.relie {
            e.insert("jeu_absent");
        }
        if !e.contains("aux_commandes") {
            e.insert("hors_vaisseau");
        }
        // Le sélecteur garde toujours un cran enfoncé : ce n'est pas un appui.
        if self.boutons.keys().any(|b| !CRANS.contains(&b.1)) {
            e.insert("bouton");
        }
        for p in ["perso1", "perso2", "perso3", "perso4"] {
            if self.tenu(p).is_some() {
                e.insert(p);
            }
        }
        if self.tir_force || self.tenu("tir").is_some() {
            if e.contains("op_minage") {
                e.insert("tir_minage");
            } else if e.contains("op_recup") {
                e.insert("tir_recup");
            } else {
                // Tolérance : l'arme n'est pas « prête » entre deux coups.
                let prete = self
                    .derniere_arme_prete
                    .is_some_and(|d| t.duration_since(d) < Duration::from_millis(600));
                let siege = e.contains("aux_commandes") || e.contains("op_tourelle");
                if siege && !e.contains("menu") && (prete || !self.cfg.tir_arme_prete) {
                    e.insert("tir");
                }
            }
        }
        if self.s.arme_prete {
            e.insert("arme_prete");
        }
        // En NAV et en armistice, aucune arme n'est prête : c'est normal.
        let permis = !["mode_nav", "mode_en_cours", "armistice"].iter().any(|x| e.contains(x));
        if permis && self.bloquees.iter().flatten().any(|d| t.duration_since(*d) >= BLOCAGE) {
            e.insert("arme_bloquee");
        }
        // Le jeu ne dit pas qu'on se bat : on le déduit, et ça retombe après quelques secondes de calme.
        if e.contains("tir") || e.contains("alerte_missile") {
            self.combat = Some(t);
        }
        let touche = ["degat_coque", "degat_bouclier"].iter().filter_map(|d| self.debut.get(d)).max().copied();
        let calme = [self.combat, touche].into_iter().flatten().max().is_none_or(|d| t.duration_since(d) > COMBAT);
        if !calme && (e.contains("aux_commandes") || e.contains("op_tourelle")) {
            e.insert("en_combat");
        }
        // Un appui long arme, le suivant annule.
        match self.tenu("autodestruction") {
            Some(d) if !self.appui_compte
                && t.duration_since(d).as_millis() >= self.cfg.autodestruction_appui_ms as u128 =>
            {
                self.appui_compte = true;
                self.autodestruction = match self.autodestruction {
                    None if e.contains("aux_commandes") => Some(t),
                    _ => None,
                };
            }
            None => self.appui_compte = false,
            _ => {}
        }
        if let Some(d) = self.autodestruction {
            let s = t.duration_since(d).as_secs_f32();
            // Au-delà, elle a été annulée autrement (clavier, autre joueur).
            if s > self.rebours_s() + 5.0 {
                self.autodestruction = None;
            } else {
                e.insert("autodestruction");
                self.s.valeurs.insert("rebours", (s / self.rebours_s()).min(1.0));
            }
        }
        self.debut.retain(|id, _| genre(id) == Some('p') || e.contains(id));
        for id in &e {
            self.debut.entry(id).or_insert(t);
        }
        e
    }

    /// Début de l'effet s'il doit jouer maintenant. Un évènement examine les conditions quand il
    /// arrive ; un état les examine sans cesse, et l'effet repart quand elles se réunissent.
    fn depart(&mut self, k: usize, r: &Regle, etats: &HashSet<&'static str>, t: Instant) -> Option<Instant> {
        let Some(d) = self.debut.get(r.quand.as_str()).copied() else {
            self.conditions.remove(&k);
            return None;
        };
        let debut = if r.si.is_empty() {
            Some(d)
        } else {
            let ok = r.si.iter().all(|c| {
                condition(c).is_some_and(|(voulu, c)| {
                    voulu == match c {
                        Condition::Etat(e) => etats.contains(e),
                        Condition::Bouton(b) => self.boutons.contains_key(&b),
                        Condition::Effet(e) => self.effets.joue(e, Duration::ZERO),
                    }
                })
            });
            let neuf = self.conditions.get(&k).is_none_or(|c| c.0 != d);
            let c = self.conditions.entry(k).or_insert((d, None));
            if genre(&r.quand) == Some('p') {
                if neuf {
                    *c = (d, ok.then_some(d));
                }
            } else {
                *c = (d, if ok { c.1.filter(|_| !neuf).or(Some(t)) } else { None });
            }
            c.1
        }?;
        (r.duree == 0 || t.duration_since(debut).as_millis() < r.duree as u128).then_some(debut)
    }

    pub fn images(&mut self, t: Instant) -> ([Image; 2], HashSet<&'static str>) {
        let etats = self.etats(t);
        let mut toile = [[[0f32; 3]; 20]; 2];
        let palette = self.cfg.palette(self.marque());
        let mut ordre: Vec<(usize, Regle)> = self.cfg.regles.iter().cloned().enumerate().filter(|(_, r)| r.actif).map(|(k, r)| (k, self.resoudre(r))).collect();
        ordre.sort_by_key(|(_, r)| r.priorite);
        // Les effets sans condition d'abord : les autres peuvent dépendre d'eux.
        let mut departs = HashMap::new();
        for avec in [false, true] {
            for (k, r) in ordre.iter().filter(|(_, r)| r.si.is_empty() != avec) {
                if let Some(d) = self.depart(*k, r, &etats, t) {
                    departs.insert(*k, d);
                    self.effets.vus.insert(format!("regle:{}", r.nom), t);
                }
            }
        }
        let couches = self.blueprints(t, &etats, &palette);
        for (_, k, l) in &couches {
            if l.iter().any(|c| match c {
                Couche::Points(p) => p.iter().flatten().any(Option::is_some),
                Couche::Anim(_) => true,
            }) {
                self.effets.vus.insert(format!("bp:{}", self.cfg.blueprints[*k].id), t);
            }
        }
        self.effets.avant = Some(t);
        self.effets.vus.retain(|_, v| t.duration_since(*v) < Duration::from_secs(61));
        let mut couches = couches.into_iter().peekable();
        let seul = self.suivi.as_ref().filter(|s| s.0.seul).and_then(|s| self.cfg.blueprints.iter().position(|b| b.id == s.0.id));
        if let Some(i) = seul {
            ordre.clear();
            couches = couches.filter(|c| c.1 == i).collect::<Vec<_>>().into_iter().peekable();
        }
        for (k, r) in &ordre {
            // À priorité égale, le blueprint passe devant l'effet.
            while let Some((_, b, l)) = couches.next_if(|c| c.0 < r.priorite) {
                for c in l {
                    self.peindre_couche(&mut toile, &palette, b, c, t);
                }
            }
            let Some(d) = departs.get(k) else { continue };
            let dt = t.duration_since(*d);
            // Valeur absente (vaisseau sans bouclier…) : on laisse voir dessous.
            let v = match self.s.valeurs.get(r.valeur.as_str()) {
                Some(v) => *v,
                None if r.valeur.is_empty() => 1.0,
                None if matches!(r.anim.as_str(), "jauge" | "remplissage" | "degrade" | "rebours") => continue,
                None => 0.3,
            };
            let (d, hz) = (*d, self.hz(r, v));
            let phase = self.phase((*k, 0), d, t, hz);
            self.peindre(&mut toile, &palette, r, dt, phase, v);
        }
        for (_, b, l) in couches {
            for c in l {
                self.peindre_couche(&mut toile, &palette, b, c, t);
            }
        }
        // Dans l'éditeur, on ne voit que l'animation dessinée.
        self.apercu.take_if(|(_, d)| t.duration_since(*d) > Duration::from_secs(4));
        if let Some((e, _)) = &self.apercu {
            let vu = |l: &[Option<Couleur>; 20]| l.map(|c| c.map_or([0.0; 3], |c| c.rgb(&palette).map(f32::from)));
            toile = if self.essai.is_some() { [[[0.0; 3]; 20]; 2] } else { [vu(&e.g), vu(&e.d)] };
        }
        self.essai.take_if(|e| e.continu && t.duration_since(e.vu) > Duration::from_secs(4));
        if let Some(e) = self.essai.as_mut() {
            let (continu, duree) = (e.continu, Duration::from_millis(e.regle.duree as u64));
            // Un effet bref recommence après une courte pause.
            if continu && e.regle.duree > 0 && t.duration_since(e.debut) >= duree + Duration::from_millis(600) {
                e.debut = t;
            }
            let (r, d) = (e.regle.clone(), e.debut);
            let r = self.resoudre(r);
            let dt = t.duration_since(d);
            let fin = if r.duree > 0 { duree } else { ESSAI };
            if continu {
                toile = [[[0.0; 3]; 20]; 2];
            }
            if dt < fin || (continu && r.duree == 0) {
                // Pendant un essai, la valeur balaie de plein à vide (ou l'inverse).
                let k = dt.as_secs_f32() / fin.as_secs_f32();
                let monte = r.anim == "rebours" || r.valeur.starts_with("qt");
                let v = match (continu && r.duree == 0, monte) {
                    (true, true) => (dt.as_secs_f32() / 8.0).fract(),
                    (true, false) => essai_valeur(dt.as_secs_f32()),
                    (false, true) => k,
                    (false, false) => 1.0 - k,
                };
                let hz = self.hz(&r, v);
                let phase = self.phase((usize::MAX, 0), d, t, hz);
                self.peindre(&mut toile, &palette, &r, dt, phase, v);
            } else if !continu {
                self.essai = None;
            }
        }
        let l = self.cfg.luminosite;
        let img = toile.map(|c| {
            // Arrondi : évite d'inonder le stick de variations invisibles.
            (0u8..20).zip(c.map(|c| c.map(|v| ((v * l / 8.0).round() * 8.0).clamp(0.0, 255.0) as u8))).collect()
        });
        (img, etats)
    }

    fn peindre(&self, toile: &mut [[[f32; 3]; 20]; 2], palette: &Palette, r: &Regle, dt: Duration, phase: f32, valeur: f32) {
        let perso = self.cfg.animation(&r.anim).map(|a| {
            let total = a.total();
            let ms = dt.as_secs_f32() * 1000.0;
            let t = if !r.valeur.is_empty() {
                // L'avancement suit la valeur ; juste sous la fin, pour ne pas reboucler.
                valeur.clamp(0.0, 0.9999) * total
            } else if r.vitesse > 0.0 {
                ms * r.vitesse
            } else if r.quand == "tir" && a.boucle {
                phase * total // un tour par coup
            } else {
                ms
            };
            (a, t)
        });
        let couleurs: Vec<Rgb> = r.couleurs.iter().map(|c| c.rgb(palette)).collect();
        let ctx = Ctx {
            couleurs: &couleurs,
            dt: dt.as_secs_f32(),
            p: if r.duree > 0 { dt.as_secs_f32() * 1000.0 / r.duree as f32 } else { (dt.as_secs_f32() / 1.0).min(1.0) },
            phase,
            valeur,
        };
        for (k, cote) in COTES.into_iter().enumerate() {
            if !r.cote.contient(cote) {
                continue;
            }
            let appuyes: Vec<u8> = self
                .boutons
                .keys()
                .filter(|b| b.0 == cote)
                .filter_map(|b| led_du_bouton(b.1))
                .collect();
            let l = leds(&r.zones, &appuyes);
            for (i, led) in l.iter().enumerate() {
                let (c, a) = match perso {
                    Some((x, t)) => x.led(palette, k == 1, *led as usize, t),
                    None => anim::led(&r.anim, *led, i, l.len(), &ctx),
                };
                let x = &mut toile[k][*led as usize];
                *x = std::array::from_fn(|j| x[j] + (c[j] - x[j]) * a);
            }
        }
    }
}

/// Transforme un effet d'origine en étapes modifiables, avec les couleurs du moment.
pub fn decouper(r: &Regle, palette: &Palette) -> Animation {
    let couleurs: Vec<Rgb> = r.couleurs.iter().map(|c| c.rgb(palette)).collect();
    let hz = if r.vitesse > 0.0 { r.vitesse } else if r.quand == "tir" { 8.0 } else { 1.0 };
    let a = r.anim.as_str();
    let valeur = matches!(a, "jauge" | "remplissage" | "degrade");
    let boucle = matches!(a, "helice" | "defilement" | "convergence" | "balancier" | "respiration" | "clignote" | "impulsion" | "coeur" | "rotation" | "alterne" | "etincelles" | "neon" | "braise" | "lanternes" | "vague" | "rebours");
    let net = matches!(a, "fixe" | "clignote" | "alterne" | "etincelles" | "initialisation" | "extinction");
    let total = match a {
        "fixe" => 1000.0,
        "etincelles" => 12_000.0 / hz,
        "neon" | "braise" | "lanternes" => 6000.0 / hz,
        "rebours" => 1000.0,
        _ if boucle => 1000.0 / hz,
        _ if valeur || r.duree == 0 => 1000.0,
        _ => r.duree as f32,
    }
    .min(60_000.0);
    let n = match a {
        "fixe" => 1,
        "clignote" | "alterne" => 2,
        "etincelles" | "neon" | "braise" | "lanternes" => 24,
        _ if valeur => 16,
        _ if boucle => ((total / 25.0) as usize).clamp(2, 16),
        _ => ((total / 70.0) as usize).clamp(4, 40),
    };
    let l = match leds(&r.zones, &[]) {
        l if l.is_empty() => (0..20).collect(),
        l => l,
    };
    let etapes = (0..n)
        .map(|i| {
            let k = (i as f32 + if net { 0.5 } else { 0.0 }) / n as f32;
            // La dernière image d'une jauge doit être la valeur pleine.
            let valeur = if a == "rebours" { 0.0 } else { i as f32 / (n - 1).max(1) as f32 };
            let ctx = Ctx { couleurs: &couleurs, dt: k * total / 1000.0, p: k, phase: k * total / 1000.0 * hz, valeur };
            let mut x = [None; 20];
            for (i, led) in l.iter().enumerate() {
                let (c, o) = anim::led(a, *led, i, l.len(), &ctx);
                if o > 0.06 {
                    x[*led as usize] = Some(Couleur::Fixe(c.map(|v| (v * o).round().clamp(0.0, 255.0) as u8)));
                }
            }
            let cote = |c| if r.cote == Cotes::Deux || r.cote == c { x } else { [None; 20] };
            Etape {
                ms: ((total / n as f32) as u32).clamp(20, 10_000),
                fondu: !net,
                g: cote(Cotes::Gauche),
                d: cote(Cotes::Droite),
            }
        })
        .collect();
    Animation { id: "x".into(), nom: r.nom.clone(), boucle, etapes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim::ANIMS, signaux::lire};
    use sc_telemetry_proto::v1::*;

    const D: Cote = Cote::Droite;

    fn trame(f: impl FnOnce(&mut VehicleState, &mut WeaponsFrame, &mut ActorState)) -> TelemetryStreamResponse {
        let mut v = VehicleState {
            name: "Gladius".into(),
            class_name: "AEGS_Gladius".into(),
            health: Some(1.0),
            shields: Some(VehicleShields { level: 1.0, faces: vec![1.0; 4] }),
            master_mode: Some(VehicleMasterModeState { mode: 2, spooled: true }),
            ..Default::default()
        };
        let mut w = WeaponsFrame {
            weapons: vec![WeaponState { name: "CF-227 Badger Laser Repeater".into(), ready_to_fire: true, contained_in_preset: true, ..Default::default() }],
            countermeasures: vec![Countermeasures { r#type: 1, amount: 25 }],
            ..Default::default()
        };
        let mut a = ActorState { uec_balance: 1000, ..Default::default() };
        f(&mut v, &mut w, &mut a);
        TelemetryStreamResponse {
            vehicle: Some(VehicleFrame { state: Some(v) }),
            weapons: Some(w),
            actor: Some(ActorFrame { state: Some(a), ..Default::default() }),
            ..Default::default()
        }
    }

    fn passer(m: &mut Moteur, f: TelemetryStreamResponse, t: Instant) -> Vec<&'static str> {
        let s = lire(&f, &m.s);
        m.trame(Some(s), t)
    }

    fn moteur() -> (Moteur, Instant) {
        let mut c = Config::defaut();
        c.touches.insert("tir".into(), vec![(D, 1)]);
        c.touches.insert("autodestruction".into(), vec![(D, 9)]);
        (Moteur::new(c), Instant::now())
    }

    #[test]
    fn evenements() {
        let (mut m, t) = moteur();
        assert_eq!(passer(&mut m, trame(|_, _, _| {}), t), ["monte"]);
        let casse = |v: &mut VehicleState, b: f32| {
            v.shields.as_mut().unwrap().faces[0] = b;
            v.health = Some(0.9);
        };
        let e = passer(&mut m, trame(|v, w, a| {
            casse(v, 0.5);
            v.master_mode.as_mut().unwrap().mode = 1;
            w.countermeasures[0].amount = 24;
            a.uec_balance = 1500;
            a.crime_stat = 1;
        }), t);
        for x in ["degat_coque", "degat_bouclier", "vers_nav", "leurre", "argent_gagne", "crime_monte"] {
            assert!(e.contains(&x), "{x} absent de {e:?}");
        }
        // Couper les boucliers n'est pas un impact.
        let e = passer(&mut m, trame(|v, _, a| {
            casse(v, 0.0);
            a.crime_stat = 1;
            a.uec_balance = 1500;
            v.power = Some(VehiclePowerState { powerplants: true, ..Default::default() });
        }), t);
        assert!(!e.contains(&"degat_bouclier"), "{e:?}");
        // Changer de vaisseau n'est pas un dégât.
        let e = passer(&mut m, trame(|v, _, _| { v.class_name = "X".into(); v.health = Some(0.2) }), t);
        assert!(e.contains(&"monte") && !e.contains(&"degat_coque"), "{e:?}");
    }

    #[test]
    fn tir_seulement_si_possible() {
        let (mut m, t) = moteur();
        passer(&mut m, trame(|_, _, _| {}), t);
        m.bouton((D, 1), true, t);
        assert!(m.etats(t).contains("tir"));
        assert_eq!(m.s.cadence, 8.0);
        let tard = t + Duration::from_secs(1);
        passer(&mut m, trame(|_, w, _| w.weapons[0].ready_to_fire = false), tard);
        assert!(!m.etats(tard).contains("tir"), "arme en surchauffe");
        passer(&mut m, trame(|_, _, a| a.operator_mode = Some(7)), tard);
        let e = m.etats(tard);
        assert!(e.contains("tir_minage") && !e.contains("tir"));
        m.bouton((D, 1), false, tard);
        assert!(!m.etats(tard).contains("tir_minage"));
    }

    #[test]
    fn jauges_de_leurres() {
        let (mut m, t) = moteur();
        let pods = |l, b| trame(move |_, w, _| {
            w.countermeasures = vec![Countermeasures { r#type: 1, amount: l }, Countermeasures { r#type: 2, amount: b }];
        });
        passer(&mut m, pods(40, 0), t);
        assert_eq!(m.s.valeurs.get("leurres"), Some(&1.0));
        assert!(!m.s.valeurs.contains_key("brouilleurs"), "le vaisseau n'en a pas");
        assert_eq!(passer(&mut m, pods(10, 0), t), ["leurre"]);
        assert_eq!(m.s.valeurs["leurres"], 0.25);
        // Descendre puis remonter ne remet pas la jauge à plein ; réarmer, si.
        passer(&mut m, TelemetryStreamResponse::default(), t);
        passer(&mut m, pods(10, 0), t);
        assert_eq!(m.s.valeurs["leurres"], 0.25);
        passer(&mut m, pods(0, 0), t);
        assert_eq!(m.s.valeurs["leurres"], 0.0);
        passer(&mut m, pods(40, 0), t);
        assert_eq!(m.s.valeurs["leurres"], 1.0);
        // Visible même pendant une alerte missile : l'avant du groupe s'éteint, l'arrière reste.
        let feu = |l| trame(move |v, w, _| {
            w.countermeasures[0].amount = l;
            v.annunciators = Some(VehicleAnnunciator { misl: 5, ..Default::default() });
        });
        let somme = |m: &mut Moteur| -> u32 {
            let i = m.images(t + Duration::from_millis(100)).0;
            leds(&["boutons_gauche".into()], &[]).iter().map(|l| i[0][l].iter().map(|v| *v as u32).sum::<u32>()).sum()
        };
        passer(&mut m, feu(38), t);
        let haut = somme(&mut m);
        passer(&mut m, feu(12), t);
        let bas = somme(&mut m);
        assert!(haut > bas * 2, "{haut} puis {bas}");
    }

    #[test]
    fn arme_a_sec() {
        let (mut m, t) = moteur();
        let s = |x| t + Duration::from_millis(x);
        // Deux armes dans le groupe, dont une seule se vide.
        let f = |prete, mode| trame(move |v, w, _| {
            v.master_mode.as_mut().unwrap().mode = mode;
            w.weapons[0].is_powered = true;
            w.weapons.push(WeaponState { ready_to_fire: prete, ..w.weapons[0].clone() });
        });
        passer(&mut m, f(true, 2), t);
        let e = m.etats(s(5000));
        assert!(e.contains("arme_prete") && !e.contains("arme_bloquee"));
        passer(&mut m, f(false, 2), s(5000));
        assert!(!m.etats(s(6000)).contains("arme_bloquee"), "entre deux coups");
        let e = m.etats(s(7600));
        assert!(e.contains("arme_prete") && e.contains("arme_bloquee"));
        passer(&mut m, f(false, 1), s(7700));
        assert!(!m.etats(s(7700)).contains("arme_bloquee"), "normal en NAV");
        passer(&mut m, f(true, 2), s(7800));
        assert!(!m.etats(s(7800)).contains("arme_bloquee"));
    }

    #[test]
    fn le_pouce_pulse_au_rythme_du_tir() {
        let (mut m, t) = moteur();
        passer(&mut m, trame(|_, _, _| {}), t);
        let t = t + Duration::from_secs(5); // après l'animation d'embarquement
        passer(&mut m, trame(|_, _, _| {}), t);
        m.bouton((D, 1), true, t);
        let mut lum = |ms| {
            let x = t + Duration::from_millis(ms);
            m.derniere_arme_prete = Some(x);
            m.images(x).0[1][&0][1]
        };
        let v: Vec<u8> = (0..100).map(|i| lum(i * 10)).collect();
        let montees = v.windows(2).filter(|w| w[1] > w[0] && w[1] - w[0] > 60).count();
        assert!((6..=8).contains(&montees), "{montees} impulsions/s : {v:?}");
    }

    #[test]
    fn autodestruction_armee_annulee_explosee() {
        let (mut m, t) = moteur();
        let s = |x| t + Duration::from_millis(x);
        passer(&mut m, trame(|_, _, _| {}), t);
        m.bouton((D, 9), true, t);
        assert!(!m.etats(s(500)).contains("autodestruction"), "appui trop court");
        assert!(m.etats(s(900)).contains("autodestruction"));
        m.bouton((D, 9), false, s(1000));
        assert!(m.etats(s(1100)).contains("autodestruction"));
        m.bouton((D, 9), true, s(2000));
        assert!(!m.etats(s(3000)).contains("autodestruction"), "second appui = annulée");
        assert!(!m.destruction("Autre", true, s(3000)));
        assert!(m.destruction("AEGS_Gladius", true, s(3000)));
        m.trame(Some(m.s.clone()), s(20_000));
        m.aux_commandes_vu = None;
        assert!(!m.destruction("AEGS_Gladius", false, s(20_000)), "celui d'un autre joueur");
    }

    /// Le code de couleurs tient chez toutes les marques : au repos rien ne bouge, et les phases ne se confondent pas.
    #[test]
    fn phases_lisibles_chez_toutes_les_marques() {
        use crate::simu::Simu;
        let base = || Simu { vaisseau: true, allume: true, siege: 0, ..Default::default() };
        let phases = || [
            ("scm", base(), false), ("nav", Simu { mode: 1, ..base() }, false), ("furtif", Simu { mode: 3, ..base() }, false),
            ("posé", Simu { pose: true, ..base() }, false), ("boost", Simu { boost: true, ..base() }, false), ("combat", Simu { siege: 3, ..base() }, true),
            ("minage", Simu { siege: 7, ..base() }, false), ("récupération", Simu { siege: 11, ..base() }, false), ("missiles", Simu { siege: 5, ..base() }, false),
        ];
        for q in palette::MARQUES.iter() {
            let mut vues: Vec<(&str, Vec<[u8; 3]>)> = Vec::new();
            for (nom, x, combat) in phases() {
                let (mut m, _) = moteur();
                m.cfg.constructeur = q.code.clone();
                let t = Instant::now();
                m.trame(Some(crate::signaux::lire(&x.trame(), &Signaux::default())), t);
                if combat {
                    m.combat = Some(t + Duration::from_secs(4));
                }
                let mut image = |ms| { let i = m.images(t + Duration::from_millis(ms)).0; [0x11u8, 0x12, 0x08, 0x09].map(|l| i[0][&l]).to_vec() };
                image(0);
                let (a, b) = (image(5000), image(5350));
                assert_eq!(a, b, "{} : {nom} bouge", q.code);
                for (autre, v) in &vues {
                    let ecart = a.iter().zip(v).map(|(x, y)| (0..3).map(|j| x[j].abs_diff(y[j]) as u32).sum::<u32>()).sum::<u32>() / 4;
                    assert!(ecart > 60, "{} : {nom} ressemble à {autre} ({ecart})", q.code);
                }
                vues.push((nom, a));
            }
        }
    }

    #[test]
    fn cycle_du_vaisseau_simule() {
        use crate::simu::Simu;
        let (mut m, t) = moteur();
        m.simuler(true);
        let mut x = Simu::default();
        let pas = |m: &mut Moteur, x: &Simu| passer(m, x.trame(), t);
        assert!(pas(&mut m, &x).is_empty());
        assert!(m.etats(t).contains("hors_vaisseau"));
        let i = m.images(t).0;
        assert!(i[0].values().all(|c| *c == i[0][&0] && c[0] > 0 && c[0] < 80), "blanc tamisé partout");
        x.vaisseau = true;
        assert_eq!(pas(&mut m, &x), ["monte"]);
        assert!(m.etats(t).contains("moteur_coupe") && !m.etats(t).contains("hors_vaisseau"));
        x.allume = true;
        assert_eq!(pas(&mut m, &x), ["allumage"]);
        x.boucliers_coupes = true;
        assert_eq!(pas(&mut m, &x), ["bouclier_off"]);
        x.boucliers_coupes = false;
        assert_eq!(pas(&mut m, &x), ["bouclier_on"]);
        x.boucliers[0] = 0.6;
        assert_eq!(pas(&mut m, &x), ["degat_bouclier"]);
        x.allume = false;
        assert_eq!(pas(&mut m, &x), ["extinction"]);
        x.vaisseau = false;
        assert_eq!(pas(&mut m, &x), ["descend"]);
        m.simuler(false);
        assert!(m.etats(t).contains("jeu_absent"));
    }

    #[test]
    fn effets_convertis_en_etapes() {
        for r in Config::defaut().regles {
            let mut c = Config::defaut();
            let a = decouper(&r, &c.palette("CRUS"));
            let visible = a.etapes.iter().any(|e| e.g.iter().chain(&e.d).any(|c| c.is_some()));
            assert!(visible, "{}", r.nom);
            let mut s = r.clone();
            s.anim = "perso:x".into();
            c.animations = vec![a];
            c.regles = vec![s];
            c.verifier().unwrap();
        }
    }

    #[test]
    fn signature_de_chaque_marque() {
        let t0 = Instant::now();
        let mut vues = HashSet::new();
        for q in palette::MARQUES.iter() {
            let (mut m, _) = moteur();
            m.cfg.constructeur = q.code.clone();
            let r = Regle { anim: "signature".into(), vitesse: 0.6, ..m.cfg.regles.iter().find(|r| r.nom == "Mode SCM").unwrap().clone() };
            let x = m.resoudre(r);
            assert_eq!(x.anim, q.signature);
            assert_eq!(x.vitesse, q.rythme * 0.6);
            let r = m.cfg.regles.iter().find(|r| r.anim == "entree").unwrap().clone();
            assert_eq!(m.resoudre(r.clone()).anim, q.entree);
            // La mise en route touche toutes les LED.
            let mut allumees = HashSet::new();
            m.essayer(r, t0);
            for k in 0..60 {
                for (l, c) in m.images(t0 + Duration::from_millis(k * 40)).0[0].iter() {
                    if *c != [0; 3] {
                        allumees.insert(*l);
                    }
                }
            }
            assert_eq!(allumees.len(), 20, "{}", q.code);
            vues.insert((q.signature.clone(), q.couleurs["lumiere"].rgb(&[[0; 3]; 12])));
        }
        assert_eq!(vues.len(), palette::MARQUES.len(), "deux marques identiques");
    }

    #[test]
    fn couleurs_du_constructeur() {
        let (mut m, t) = moteur();
        let mut x = crate::simu::Simu { vaisseau: true, allume: true, classe: "DRAK_Cutlass_Black".into(), ..Default::default() };
        m.simuler(true);
        m.cfg.regles.retain(|r| r.nom == "Logo du constructeur");
        // Couleur seule : l'animation propre à chaque marque a son test.
        m.cfg.regles[0].anim = "fixe".into();
        passer(&mut m, x.trame(), t);
        assert_eq!(m.marque(), "DRAK");
        let orange = m.images(t).0[0][&1];
        assert!(orange[0] > orange[2] + 100, "{orange:?}");
        x.classe = "CRUS_Spirit_C1".into();
        passer(&mut m, x.trame(), t);
        let bleu = m.images(t).0[0][&1];
        assert!(bleu[2] > bleu[0] + 80, "{bleu:?}");
        m.cfg.constructeur = "DRAK".into();
        assert_eq!(m.images(t).0[0][&1], orange);
        m.cfg.palettes.insert("DRAK".into(), [("lumiere".to_owned(), Couleur::Fixe([0, 240, 0]))].into());
        m.cfg.verifier().unwrap();
        assert_eq!(m.images(t).0[0][&1], [0, 240, 0]);
    }

    #[test]
    fn quantum_utilise_toutes_les_led() {
        let (mut m, t) = moteur();
        let mut x = crate::simu::Simu { vaisseau: true, allume: true, mode: 1, qt: 3, qt_charge: 1.0, ..Default::default() };
        m.simuler(true);
        passer(&mut m, x.trame(), t);
        let mut avant = 0;
        for k in 1..=8 {
            x.qt_calibration = k as f32 / 8.0;
            passer(&mut m, x.trame(), t);
            let t = t + Duration::from_millis(4000 + k * 200);
            let i = &m.images(t).0[0];
            assert!(i.values().all(|c| c.iter().any(|v| *v > 0)), "LED éteinte : {i:?}");
            let plein: u32 = anim::ANNEAU.iter().map(|l| i[l].iter().map(|v| *v as u32).sum::<u32>()).sum();
            assert!(plein > avant, "l'anneau doit se remplir");
            avant = plein;
        }
    }

    #[test]
    fn animation_perso_jouee_par_un_effet() {
        let (mut m, t) = moteur();
        let e = |c| Etape { ms: 100, fondu: false, g: [Some(Couleur::Fixe(c)); 20], d: [None; 20] };
        m.cfg.animations = vec![Animation { id: "x".into(), nom: "x".into(), boucle: true, etapes: vec![e([240, 0, 0]), e([0, 240, 0])] }];
        let mut r = m.cfg.regles.iter().find(|r| r.quand == "toujours").unwrap().clone();
        (r.anim, r.zones) = ("perso:x".into(), vec!["led:0".into()]);
        m.cfg.regles = vec![r];
        let ms = Duration::from_millis;
        m.images(t);
        assert_eq!(m.images(t + ms(50)).0[0][&0], [240, 0, 0]);
        let i = m.images(t + ms(150)).0;
        assert_eq!((i[0][&0], i[0][&1], i[1][&0]), ([0, 240, 0], [0; 3], [0; 3]));
        // Suivi d'une valeur : plein = dernière étape.
        m.cfg.regles[0].valeur = "coque".into();
        m.s.valeurs.insert("coque", 1.0);
        assert_eq!(m.images(t + ms(20)).0[0][&0], [0, 240, 0]);
        // L'éditeur passe devant, puis rend la main.
        m.apercu(Some(e([0, 0, 240])), t);
        assert_eq!(m.images(t + ms(20)).0[0][&5], [0, 0, 240]);
        assert_eq!(m.images(t + ms(5000)).0[0][&5], [0; 3]);
    }

    #[test]
    fn essai_en_continu() {
        let (mut m, t) = moteur();
        let ms = |x| t + Duration::from_millis(x);
        let mut r = m.cfg.regles[0].clone();
        r.quand = "degat_coque".into();
        r.anim = "fixe".into();
        r.valeur.clear();
        r.zones = vec!["pouce".into()];
        r.couleurs = vec![Couleur::Fixe([255, 0, 0])];
        r.duree = 300;
        let mut allume = Vec::new();
        for k in 0..400 {
            if k % 50 == 0 {
                if k == 200 {
                    r.couleurs = vec![Couleur::Fixe([0, 0, 255])];
                }
                m.essayer_en_continu(r.clone(), ms(k * 20));
            }
            let i = m.images(ms(k * 20)).0;
            assert_eq!(i[0][&4], [0; 3], "seul l'effet essayé est visible");
            allume.push(i[0][&0]);
        }
        assert!(allume[..200].contains(&[255, 0, 0]) && allume[100..200].contains(&[0; 3]), "il bat en boucle");
        assert!(allume[200..].contains(&[0, 0, 255]) && !allume[200..].contains(&[255, 0, 0]), "la modification se voit en route");
        assert!(m.en_test());
        m.images(ms(13_000));
        assert!(!m.en_test(), "la page fermée, le jeu reprend la main");
    }

    #[test]
    fn toutes_les_regles_sont_visibles() {
        let (mut m, t) = moteur();
        m.cfg.regles.iter_mut().for_each(|r| r.actif = false);
        for r in Config::defaut().regles {
            let nom = r.nom.clone();
            let touche = r.zones == ["touche"];
            if touche {
                m.bouton((D, 5), true, t);
            }
            m.essayer(r, t);
            let vu = (0..40).any(|i| m.images(t + Duration::from_millis(i * 25)).0.iter().any(|x| x.values().any(|c| *c != [0; 3])));
            // « Mode découplé » éteint la moitié des boutons, c'est son rôle.
            assert!(vu || nom == "Mode découplé", "« {nom} » n'allume rien");
            m.boutons.clear();
        }
    }

    #[test]
    fn effet_sous_conditions() {
        let mut c = Config::defaut();
        c.luminosite = 1.0;
        let prends = |n: &str| Config::defaut().regles.into_iter().find(|r| r.nom == n).unwrap();
        let (mut a, mut b) = (prends("Coque touchée"), prends("Bouton appuyé"));
        a.duree = 200;
        a.si = vec!["bouton:droite:5".into()];
        // « Toujours », tant que A joue et que le bouton 6 n'est pas tenu.
        b.quand = "toujours".into();
        b.si = vec!["effet:regle:Coque touchée".into(), "!bouton:droite:6".into()];
        c.regles = vec![a, b];
        c.verifier().unwrap();
        let t0 = Instant::now();
        let ms = |x: u64| t0 + Duration::from_millis(x);
        let joue = |m: &Moteur, n: &str| m.effets.joue(&format!("regle:{n}"), Duration::ZERO);
        let touche = |m: &mut Moteur, t: Instant| {
            let mut s = Signaux::default();
            s.evts.push("degat_coque");
            m.trame(Some(s), t);
            m.images(t);
        };
        let mut m = Moteur::new(c.clone());
        touche(&mut m, ms(0));
        assert!(!joue(&m, "Coque touchée"));
        // Appuyer après coup ne rattrape pas l'évènement passé.
        m.bouton((D, 5), true, ms(10));
        m.images(ms(10));
        assert!(!joue(&m, "Coque touchée") && !joue(&m, "Bouton appuyé"));
        touche(&mut m, ms(20));
        assert!(joue(&m, "Coque touchée"));
        // Lâcher en route ne coupe pas l'évènement en cours.
        m.bouton((D, 5), false, ms(30));
        m.images(ms(30));
        assert!(joue(&m, "Coque touchée") && joue(&m, "Bouton appuyé"));
        m.bouton((D, 6), true, ms(40));
        m.images(ms(40));
        assert!(!joue(&m, "Bouton appuyé"));
        m.bouton((D, 6), false, ms(50));
        m.images(ms(50));
        assert!(joue(&m, "Bouton appuyé"));
        m.images(ms(400));
        m.images(ms(420));
        assert!(!joue(&m, "Coque touchée") && !joue(&m, "Bouton appuyé"));
        for faux in ["boost", "etat:rien", "bouton:haut:5", "effet:Nom", "!"] {
            c.regles[0].si = vec![faux.into()];
            assert!(c.verifier().is_err(), "{faux}");
        }
    }

    #[test]
    fn presets_au_selecteur_et_a_la_molette() {
        use crate::config::Preset;
        let (mut m, t) = moteur();
        let nom = m.cfg.regles[0].nom.clone();
        let p = |id: &str, b: Vec<Bouton>, lum: f32, oui: bool| Preset { id: id.into(), nom: id.into(), boutons: b, luminosite: lum, effets: [(format!("regle:{nom}"), oui), ("bp:supprime".into(), true)].into() };
        m.cfg.presets = vec![p("combat", vec![(D, 20)], 1.0, true), p("discret", vec![(D, 21)], 0.2, false), p("croisiere", vec![], 0.6, true)];
        m.cfg.preset_suivant = vec![(D, 10)];
        m.cfg.preset_precedent = vec![(D, 9)];
        m.cfg.verifier().unwrap();
        let autres: Vec<bool> = m.cfg.regles[1..].iter().map(|r| r.actif).collect();
        let etat = |m: &Moteur| (m.cfg.preset.clone(), m.cfg.luminosite, m.cfg.regles[0].actif);
        assert!(m.geste(D, Geste::Deja(21), t), "le cran déjà choisi s'applique au démarrage");
        assert_eq!(etat(&m), ("discret".into(), 0.2, false));
        assert!(!m.etats(t).contains("bouton"), "un cran n'est pas un appui");
        assert!(!m.geste(D, Geste::Bouton(21, false), t) && m.geste(D, Geste::Bouton(20, true), t));
        assert_eq!(etat(&m), ("combat".into(), 1.0, true));
        for (b, id) in [(9, "croisiere"), (10, "combat"), (10, "discret")] {
            assert!(m.geste(D, Geste::Bouton(b, true), t));
            assert_eq!(m.cfg.preset, id);
        }
        assert!(!m.geste(D, Geste::Deja(10), t) && !m.geste(D, Geste::Bouton(5, true), t));
        assert_eq!(autres, m.cfg.regles[1..].iter().map(|r| r.actif).collect::<Vec<_>>(), "le reste ne bouge pas");
        m.cfg.presets.clear();
        assert!(!m.geste(D, Geste::Bouton(9, true), t) && !m.geste(D, Geste::Bouton(10, true), t));
    }

    #[test]
    fn animations_bornees() {
        for (a, _) in ANIMS {
            for led in 0..20 {
                for i in 0..200 {
                    let k = i as f32 / 100.0;
                    let c = Ctx { couleurs: &[[255, 0, 10], [0, 255, 90]], dt: k * 5.0, p: k.min(1.0), phase: k * 15.0, valeur: k };
                    let (c, al) = anim::led(a, led, 1, 8, &c);
                    assert!((0.0..=1.0).contains(&al) && c.iter().all(|v| (0.0..=255.0).contains(v)), "{a}");
                }
            }
        }
    }
}
