//! Blueprints : des blocs reliés par des fils, pour écrire ses propres conditions et effets de LED.
//!
//! Deux sortes de fils. Les fils d'action (« exec ») portent des impulsions : un évènement part, et
//! les blocs s'exécutent l'un après l'autre. Les fils de donnée portent un nombre ou une couleur,
//! recalculés à chaque image. Un oui/non est un nombre : vrai au-dessus de 0,5.
use crate::{
    anim::{position, ANIMS, ANNEAU},
    config::{leds, zone_connue, Cotes, Regle},
    palette::{Couleur, Palette, MARQUES},
    entrees::{AXES, CHAPEAU, CRANS},
    signaux::genre,
    usb::Cote,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    f32::consts::TAU,
    time::{Duration, Instant},
};

/// Entrée : (id, nom, type, valeur sans fil). Types : x action, b oui/non, n nombre, c couleur.
pub type Entree = (&'static str, &'static str, char, &'static str);
pub type Sortie = (&'static str, &'static str, char);
/// Réglage : (id, nom, sorte, valeur de départ).
pub type Reglage = (&'static str, &'static str, &'static str, &'static str);

#[derive(Serialize)]
pub struct Genre {
    pub id: &'static str,
    pub nom: &'static str,
    pub famille: &'static str,
    pub aide: &'static str,
    pub entrees: &'static [Entree],
    pub sorties: &'static [Sortie],
    pub reglages: &'static [Reglage],
}

macro_rules! g {
    ($id:literal, $nom:literal, $fam:literal, $aide:literal, [$($e:expr),*], [$($s:expr),*], [$($r:expr),*]) => {
        Genre { id: $id, nom: $nom, famille: $fam, aide: $aide, entrees: &[$($e),*], sorties: &[$($s),*], reglages: &[$($r),*] }
    };
}

const GO: Entree = ("go", "", 'x', "");
const SUITE: Sortie = ("go", "", 'x');
const R: Sortie = ("r", "", 'n');
const OUI: Sortie = ("r", "", 'b');
const ZONES: Reglage = ("zones", "LED", "zones", "[\"pouce\",\"logo\",\"anneau\",\"boutons_gauche\",\"boutons_droite\"]");
const COTE: Reglage = ("cote", "Stick", "choix:deux=Les deux|gauche=Gauche|droite=Droite", "deux");
const COTE1: Reglage = ("cote", "Stick", "choix:gauche=Gauche|droite=Droite", "droite");
const ORDRE: Reglage = ("ordre", "Couche", "entier", "0");

pub const GENRES: &[Genre] = &[
    g!("evt", "Évènement du jeu", "Évènements", "Part une fois, à l'instant où le jeu signale l'évènement.", [], [SUITE], [("signal", "", "signal:p", "degat_bouclier")]),
    g!("debut", "État qui change", "Évènements", "Part quand un état du jeu commence, puis quand il finit.", [], [("go", "Commence", 'x'), ("fin", "Finit", 'x')], [("signal", "", "signal:e", "boost")]),
    g!("front", "Condition qui bascule", "Évènements", "Part à l'instant où la condition devient vraie, ou redevient fausse.", [("si", "Condition", 'b', "0")], [("go", "Devient vraie", 'x'), ("fin", "Devient fausse", 'x')], []),
    g!("bouton", "Bouton du joystick", "Joystick", "Clique sur Apprendre puis appuie sur le bouton voulu. L'outil le regarde, il n'appuie jamais à ta place.", [], [("go", "Appuyé", 'x'), ("fin", "Relâché", 'x'), ("tenu", "Tenu", 'b')], [("b", "", "bouton", "")]),
    g!("chaque", "Toutes les…", "Évènements", "Part à intervalle régulier, tant que « Actif » est vrai.", [("si", "Actif", 'b', "1"), ("s", "Secondes", 'n', "1")], [SUITE], []),
    g!("lancement", "Au démarrage", "Évènements", "Part une fois, quand le blueprint se met en marche.", [], [SUITE], []),

    g!("axe", "Axe du joystick", "Joystick", "Manche, torsion, curseur… Clique sur Apprendre puis bouge-le. « Position » va de 0 à 1, « Depuis le centre » de −1 à 1.", [("m", "Zone morte", 'n', "0.05")], [("r", "Position", 'n'), ("c", "Depuis le centre", 'n')], [("a", "", "axe", ""), ("inv", "Inverser", "coche", "0")]),
    g!("chapeau", "Chapeau", "Joystick", "Le chapeau de droite de la poignée (40) : une action par direction, et une condition tant qu'elle est tenue. Celui de gauche (30) envoie des boutons : prends « Bouton du joystick ».", [], [("h", "Haut", 'x'), ("d", "Droite", 'x'), ("b", "Bas", 'x'), ("g", "Gauche", 'x'), ("th", "Haut tenu", 'b'), ("td", "Droite tenue", 'b'), ("tb", "Bas tenu", 'b'), ("tg", "Gauche tenue", 'b')], [COTE1]),
    g!("cran", "Sélecteur à crans", "Joystick", "Le sélecteur de la base (boutons 20 à 23). Donne son cran, de 1 à 4, même s'il n'a pas bougé depuis le démarrage.", [], [("go", "Change", 'x'), ("r", "Cran", 'n')], [COTE1]),

    g!("etat", "État du jeu", "Jeu", "Vrai tant que l'état dure.", [], [OUI], [("signal", "", "signal:e", "aux_commandes")]),
    g!("encours", "Effet en cours", "Jeu", "Vrai tant qu'un effet ou un autre blueprint joue. « Délai » le garde vrai quelques secondes après la fin.", [("s", "Délai", 'n', "0")], [("go", "Commence", 'x'), ("fin", "Finit", 'x'), ("r", "", 'b')], [("effet", "", "effet", "")]),
    g!("valeur", "Valeur du jeu", "Jeu", "De 0 à 1 : 1 = plein. « Connue » est faux si le vaisseau ne donne pas cette valeur.", [], [("r", "", 'n'), ("la", "Connue", 'b')], [("signal", "", "signal:v", "bouclier")]),
    g!("mesure", "Mesure", "Jeu", "Battements du cœur par seconde, ou coups par seconde estimés pour l'arme.", [], [R], [("quoi", "", "choix:coeur=Rythme du cœur|cadence=Cadence de tir", "coeur")]),
    g!("marque", "Constructeur", "Jeu", "Vrai si le vaisseau vient de ce constructeur.", [], [OUI], [("code", "", "marque", "AEGS")]),
    g!("vaisseau", "Nom du vaisseau", "Jeu", "Vrai si le nom du vaisseau contient ce texte, par exemple « gladius ».", [], [OUI], [("texte", "", "texte", "gladius")]),

    g!("et", "Et", "Logique", "Vrai si tout est vrai.", [("a", "A", 'b', "1"), ("b", "B", 'b', "1"), ("c", "C", 'b', "1")], [OUI], []),
    g!("ou", "Ou", "Logique", "Vrai si au moins un est vrai.", [("a", "A", 'b', "0"), ("b", "B", 'b', "0"), ("c", "C", 'b', "0")], [OUI], []),
    g!("non", "Non", "Logique", "Inverse la condition.", [("a", "", 'b', "0")], [OUI], []),
    g!("compare", "Comparer", "Logique", "Compare deux nombres.", [("a", "A", 'n', "0"), ("b", "B", 'n', "0.5")], [OUI], [("op", "", "choix:<=A plus petit que B|>=A plus grand que B|==À peu près égaux", "<")]),
    g!("choisir", "Choisir un nombre", "Logique", "Donne A si la condition est vraie, sinon B.", [("si", "Condition", 'b', "0"), ("a", "Si vrai", 'n', "1"), ("b", "Sinon", 'n', "0")], [R], []),
    g!("choisir_c", "Choisir une couleur", "Logique", "Donne A si la condition est vraie, sinon B.", [("si", "Condition", 'b', "0"), ("a", "Si vrai", 'c', "@critique"), ("b", "Sinon", 'c', "@base")], [("r", "", 'c')], []),

    g!("branche", "Si… sinon", "Déroulé", "Envoie l'action d'un côté ou de l'autre selon la condition.", [GO, ("si", "Condition", 'b', "1")], [("vrai", "Vrai", 'x'), ("faux", "Faux", 'x')], []),
    g!("sequence", "Séquence", "Déroulé", "Lance les sorties dans l'ordre, au même instant.", [GO], [("1", "1", 'x'), ("2", "2", 'x'), ("3", "3", 'x'), ("4", "4", 'x')], []),
    g!("attendre", "Attendre", "Déroulé", "Laisse passer du temps avant la suite. Une action reçue pendant l'attente est ignorée.", [GO, ("s", "Secondes", 'n', "0.5")], [SUITE], []),
    g!("repeter", "Répéter", "Déroulé", "Lance « Chaque fois » plusieurs fois, puis « Fini ».", [GO, ("n", "Fois", 'n', "3"), ("s", "Secondes entre", 'n', "0.2")], [("tour", "Chaque fois", 'x'), ("fin", "Fini", 'x'), ("i", "Numéro", 'n')], []),
    g!("bascule", "Bascule", "Déroulé", "Une fois A, une fois B. « Sur A » retient la position.", [GO], [("a", "A", 'x'), ("b", "B", 'x'), ("r", "Sur A", 'b')], []),
    g!("limite", "Pas plus souvent que", "Déroulé", "Laisse passer une action, puis bloque les suivantes le temps donné.", [GO, ("s", "Secondes", 'n', "1")], [SUITE], []),
    g!("hasard", "Au hasard", "Déroulé", "Part par A ou par B, au tirage.", [GO, ("k", "Chance de A", 'n', "0.5")], [("a", "A", 'x'), ("b", "B", 'x')], []),
    g!("mettre", "Changer une variable", "Déroulé", "Garde un nombre en mémoire sous un nom.", [GO, ("v", "Valeur", 'n', "1")], [SUITE], [("var", "Nom", "var", "compteur")]),
    g!("ajouter", "Ajouter à une variable", "Déroulé", "Ajoute (ou retire, si négatif) puis reste entre les deux bornes.", [GO, ("v", "Ajouter", 'n', "1"), ("min", "Minimum", 'n', "0"), ("max", "Maximum", 'n', "10")], [SUITE], [("var", "Nom", "var", "compteur")]),

    g!("rang", "Avancer dans une liste", "Listes", "Pour une molette qui fait un appui à chaque cran : retient la place où tu en es, de 1 au nombre de places.", [("plus", "Suivant", 'x', ""), ("moins", "Précédent", 'x', ""), ("zero", "Revenir à 1", 'x', ""), ("n", "Nombre de places", 'n', "4")], [("go", "Change", 'x'), ("r", "Place", 'n')], [("tour", "Repartir au début", "coche", "1")]),
    g!("aiguille", "Aiguiller", "Listes", "Envoie l'action vers la sortie qui porte ce numéro.", [GO, ("i", "Place", 'n', "1")], [("1", "1", 'x'), ("2", "2", 'x'), ("3", "3", 'x'), ("4", "4", 'x'), ("5", "5", 'x'), ("6", "6", 'x'), ("7", "7", 'x'), ("8", "8", 'x')], []),
    g!("parmi", "Nombre dans une liste", "Listes", "Donne le nombre rangé à cette place.", [("i", "Place", 'n', "1"), ("v1", "1", 'n', "1"), ("v2", "2", 'n', "2"), ("v3", "3", 'n', "3"), ("v4", "4", 'n', "4"), ("v5", "5", 'n', "5"), ("v6", "6", 'n', "6"), ("v7", "7", 'n', "7"), ("v8", "8", 'n', "8")], [R], []),
    g!("parmi_c", "Couleur dans une liste", "Listes", "Donne la couleur rangée à cette place.", [("i", "Place", 'n', "1"), ("v1", "1", 'c', "@base"), ("v2", "2", 'c', "@accent1"), ("v3", "3", 'c', "@vif"), ("v4", "4", 'c', "@critique"), ("v5", "5", 'c', ""), ("v6", "6", 'c', ""), ("v7", "7", 'c', ""), ("v8", "8", 'c', "")], [("r", "", 'c')], []),
    g!("l_ajoute", "Ajouter à une liste", "Listes", "Range un nombre dans une liste qui grandit, jusqu'à 200 nombres.", [GO, ("v", "Nombre", 'n', "1")], [SUITE], [("liste", "Nom", "liste", "liste"), ("ou", "", "choix:fin=À la fin|debut=Au début", "fin")]),
    g!("l_retire", "Retirer d'une liste", "Listes", "Enlève un nombre de la liste, ou la vide. « Retiré » garde le dernier nombre enlevé.", [GO], [SUITE, ("v", "Retiré", 'n')], [("liste", "Nom", "liste", "liste"), ("ou", "", "choix:debut=Le premier|fin=Le dernier|tout=Tout", "debut")]),
    g!("l_lit", "Lire une liste", "Listes", "Le nombre à cette place, combien il y en a, et si la liste contient le nombre cherché.", [("i", "Place", 'n', "1"), ("x", "Nombre cherché", 'n', "0")], [("r", "Nombre", 'n'), ("n", "Combien", 'n'), ("la", "Contient", 'b')], [("liste", "Nom", "liste", "liste")]),

    g!("lire", "Variable", "Nombres", "Un nombre gardé en mémoire. Règle-le au curseur, ou branche un fil sur « Valeur » pour qu'il suive un résultat.", [("v", "Valeur", 'n', "0")], [R], [("var", "", "var", "compteur"), ("min", "Minimum", "borne", "0"), ("max", "Maximum", "borne", "1")]),
    g!("calcul", "Calcul", "Nombres", "Opération entre deux nombres.", [("a", "A", 'n', "0"), ("b", "B", 'n', "1")], [R], [("op", "", "choix:+=A + B|-=A − B|*=A × B|/=A ÷ B|min=Le plus petit|max=Le plus grand|%=Reste de A ÷ B|^=A puissance B", "+")]),
    g!("fonction", "Fonction", "Nombres", "Transforme un nombre.", [("a", "", 'n', "0")], [R], [("op", "", "choix:inverse=1 − x|abs=Sans le signe|arrondi=Arrondi|bas=Arrondi en dessous|racine=Racine carrée|doux=Départ et arrivée doux|sin=Sinus (1 = un tour)|fract=Après la virgule", "inverse")]),
    g!("plage", "Changer d'échelle", "Nombres", "Ramène un nombre d'une plage à une autre, sans en sortir.", [("a", "Nombre", 'n', "0"), ("a0", "De", 'n', "0"), ("a1", "à", 'n', "1"), ("b0", "Vers", 'n', "0"), ("b1", "à", 'n', "1")], [R], []),
    g!("lisser", "Adoucir", "Nombres", "Suit le nombre avec du retard, au lieu de sauter.", [("a", "Nombre", 'n', "0"), ("s", "Secondes", 'n', "0.3")], [R], []),

    g!("onde", "Onde", "Temps", "Va et vient entre 0 et 1. Le décalage permet de faire courir l'onde sur les LED.", [("hz", "Fois par seconde", 'n', "1"), ("d", "Décalage", 'n', "0")], [R], [("forme", "", "choix:sinus=Douce|triangle=Triangle|monte=Monte puis retombe|descend=Éclat qui s'éteint|carre=Tout ou rien", "sinus")]),
    g!("bruit", "Vacillement", "Temps", "Nombre au hasard entre 0 et 1, qui change en douceur. Différent sur chaque LED si « Par LED » est coché.", [("hz", "Fois par seconde", 'n', "4")], [R], [("led", "Par LED", "coche", "1")]),
    g!("chrono", "Chronomètre", "Temps", "Secondes écoulées depuis que la condition est vraie, sinon 0.", [("si", "Condition", 'b', "1")], [R], []),

    g!("couleur", "Couleur", "Couleurs", "Couleur fixe, ou du constructeur du vaisseau.", [], [("r", "", 'c')], [("c", "", "couleur", "@base")]),
    g!("melange", "Mélanger", "Couleurs", "0 donne A, 1 donne B, entre les deux un mélange.", [("a", "A", 'c', "@critique"), ("b", "B", 'c', "@base"), ("k", "Dosage", 'n', "0.5")], [("r", "", 'c')], []),
    g!("teinte", "Arc-en-ciel", "Couleurs", "Fabrique une couleur. La teinte fait le tour des couleurs de 0 à 1.", [("h", "Teinte", 'n', "0"), ("s", "Saturation", 'n', "1"), ("v", "Intensité", 'n', "1")], [("r", "", 'c')], []),
    g!("intensite", "Intensité", "Couleurs", "Assombrit une couleur : 1 = telle quelle, 0 = éteinte.", [("c", "Couleur", 'c', "@base"), ("k", "Intensité", 'n', "0.5")], [("r", "", 'c')], []),

    g!("led", "Position de la LED", "LED", "Où se trouve la LED en train d'être calculée : l'effet peut changer d'une LED à l'autre.", [], [("tour", "Autour de l'anneau", 'n'), ("x", "Gauche → droite", 'n'), ("y", "Avant → pilote", 'n'), ("r", "Distance au manche", 'n'), ("d", "Stick droit", 'b')], []),
    g!("allumer", "Allumer", "LED", "Colore les LED tant que « Actif » est vrai. Tout ce qui y arrive est calculé LED par LED.", [("si", "Actif", 'b', "1"), ("c", "Couleur", 'c', "@base"), ("o", "Opacité", 'n', "1")], [], [ZONES, COTE, ORDRE]),
    g!("animer", "Animer", "LED", "Joue une animation tant que « Actif » est vrai.", [("si", "Actif", 'b', "1"), ("c1", "Couleur 1", 'c', "@accent1"), ("c2", "Couleur 2", 'c', "@base:15"), ("c3", "Couleur 3", 'c', ""), ("hz", "Vitesse", 'n', "1"), ("v", "Valeur suivie", 'n', "1"), ("o", "Opacité", 'n', "1")], [], [("anim", "", "anim", "respiration"), ZONES, COTE, ORDRE]),
    g!("jouer", "Jouer une fois", "LED", "Lance une animation pendant la durée donnée, puis « Fini ».", [GO, ("stop", "Arrêter", 'x', ""), ("s", "Secondes", 'n', "0.6"), ("c1", "Couleur 1", 'c', "@vif"), ("c2", "Couleur 2", 'c', ""), ("c3", "Couleur 3", 'c', ""), ("hz", "Vitesse", 'n', "1"), ("v", "Valeur suivie", 'n', "1"), ("o", "Opacité", 'n', "1")], [("fin", "Fini", 'x'), ("r", "En cours", 'b')], [("anim", "", "anim", "flash"), ZONES, COTE, ORDRE]),

    g!("note", "Note", "Divers", "Un mot pour t'y retrouver. Sans effet.", [], [], [("texte", "", "note", "")]),
];

pub fn genre_de(id: &str) -> Option<&'static Genre> {
    GENRES.iter().find(|g| g.id == id)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Noeud {
    pub id: u32,
    pub t: String,
    pub x: f32,
    pub y: f32,
    /// Réglages et valeurs des entrées sans fil, quand ils diffèrent du départ.
    #[serde(default)]
    pub p: BTreeMap<String, Value>,
}

/// Fil d'une sortie vers une entrée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lien {
    pub de: (u32, String),
    pub a: (u32, String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blueprint {
    pub id: String,
    pub nom: String,
    pub actif: bool,
    /// Même échelle que les effets : la plus haute passe devant.
    pub priorite: i32,
    pub noeuds: Vec<Noeud>,
    pub liens: Vec<Lien>,
}

fn nombre(v: &Value) -> Option<f32> {
    match v {
        Value::Bool(b) => Some(*b as u8 as f32),
        Value::String(s) => s.parse().ok(),
        v => v.as_f64().map(|v| v as f32),
    }
    .filter(|v: &f32| v.is_finite())
}

fn couleur(t: &str) -> Option<Couleur> {
    serde_json::from_value(t.into()).ok()
}

impl Noeud {
    fn texte(&self, id: &str) -> &str {
        if let Some(Value::String(s)) = self.p.get(id) {
            return s;
        }
        let g = genre_de(&self.t);
        g.and_then(|g| g.reglages.iter().find(|r| r.0 == id).map(|r| r.3).or(g.entrees.iter().find(|e| e.0 == id).map(|e| e.3))).unwrap_or("")
    }

    fn nombre(&self, id: &str) -> f32 {
        self.p.get(id).and_then(nombre).or_else(|| self.texte(id).parse().ok()).unwrap_or(0.0)
    }

    fn zones(&self) -> Vec<String> {
        match self.p.get("zones") {
            Some(v) => serde_json::from_value(v.clone()).unwrap_or_default(),
            None => serde_json::from_str(ZONES.3).expect("zones"),
        }
    }

    fn cote(&self) -> Cotes {
        match self.texte("cote") {
            "gauche" => Cotes::Gauche,
            "droite" => Cotes::Droite,
            _ => Cotes::Deux,
        }
    }

    fn axe(&self) -> Option<(Cote, u8)> {
        serde_json::from_value(self.p.get("a")?.clone()).ok().filter(|a: &(Cote, u8)| (a.1 as usize) < AXES)
    }

    fn stick(&self) -> Cote {
        if self.texte("cote") == "gauche" { Cote::Gauche } else { Cote::Droite }
    }

    fn bouton(&self) -> Option<(Cote, u16)> {
        serde_json::from_value(self.p.get("b")?.clone()).ok()
    }
}

impl Blueprint {
    pub fn verifier(&self, anim_connue: &dyn Fn(&str) -> bool) -> Result<(), String> {
        let e = |m: String| Err(format!("blueprint « {} » : {m}", self.nom));
        if self.noeuds.len() > 300 || self.liens.len() > 1000 {
            return e("trop de blocs".into());
        }
        let mut place = HashMap::new();
        for (i, n) in self.noeuds.iter().enumerate() {
            let Some(g) = genre_de(&n.t) else { return e(format!("bloc inconnu « {} »", n.t)) };
            if place.insert(n.id, (i, g)).is_some() {
                return e("deux blocs ont le même numéro".into());
            }
            for r in g.reglages {
                let v = n.texte(r.0);
                let bon = match r.2 {
                    "signal:e" => genre(v) == Some('e'),
                    "signal:p" => genre(v) == Some('p'),
                    "signal:v" => genre(v) == Some('v'),
                    "marque" => MARQUES.iter().any(|m| m.code == v),
                    "anim" => anim_connue(v),
                    "couleur" => couleur(v).is_some(),
                    "zones" => n.zones().iter().all(|z| zone_connue(z)),
                    "axe" => n.p.get("a").is_none_or(|a| a.is_null() || n.axe().is_some()),
                    "bouton" => n.p.get("b").is_none_or(|b| b.is_null() || n.bouton().is_some()),
                    c => c.strip_prefix("choix:").is_none_or(|c| {
                        // « <=A » : l'identifiant s'arrête au premier « = » suivi d'un texte.
                        choix(c).any(|x| x == v)
                    }),
                };
                if !bon {
                    return e(format!("réglage « {} » invalide dans « {} »", r.0, g.nom));
                }
            }
            for x in g.entrees {
                let bon = match (x.2, n.p.get(x.0)) {
                    (_, None) | ('x', _) => true,
                    ('c', Some(Value::String(s))) => couleur(s).is_some() || (s.is_empty() && x.3.is_empty()),
                    ('c', _) => false,
                    (_, Some(v)) => nombre(v).is_some(),
                };
                if !bon {
                    return e(format!("valeur « {} » invalide dans « {} »", x.1, g.nom));
                }
            }
        }
        let mut pris = HashSet::new();
        let mut suites: HashMap<u32, Vec<u32>> = HashMap::new();
        for l in &self.liens {
            let (Some((_, g)), Some((_, h))) = (place.get(&l.de.0), place.get(&l.a.0)) else { return e("un fil est débranché".into()) };
            let (Some(s), Some(x)) = (g.sorties.iter().find(|s| s.0 == l.de.1), h.entrees.iter().find(|x| x.0 == l.a.1)) else {
                return e("un fil arrive sur une prise inconnue".into());
            };
            if !compatibles(s.2, x.2) {
                return e(format!("« {} » et « {} » ne vont pas ensemble", g.nom, h.nom));
            }
            if s.2 != 'x' {
                if !pris.insert(&l.a) {
                    return e(format!("deux fils sur la même entrée de « {} »", h.nom));
                }
                suites.entry(l.de.0).or_default().push(l.a.0);
            }
        }
        // Une donnée ne peut pas dépendre d'elle-même : on retire les blocs un à un.
        // Les sorties d'un bloc d'action sont gardées en mémoire, elles ne bouclent pas.
        let mut attend: HashMap<u32, usize> = HashMap::new();
        let coupe = |id: &u32| memoire(place[id].1.id);
        for (_, v) in suites.iter().filter(|(k, _)| !coupe(k)) {
            for a in v {
                *attend.entry(*a).or_default() += 1;
            }
        }
        let mut libres: Vec<u32> = self.noeuds.iter().map(|n| n.id).filter(|i| !attend.contains_key(i)).collect();
        let mut vus = 0;
        while let Some(i) = libres.pop() {
            vus += 1;
            if coupe(&i) {
                continue;
            }
            for a in suites.get(&i).into_iter().flatten() {
                let n = attend.get_mut(a).expect("compté");
                *n -= 1;
                if *n == 0 {
                    libres.push(*a);
                }
            }
        }
        if vus < self.noeuds.len() {
            return e("des fils de donnée tournent en rond".into());
        }
        Ok(())
    }
}

fn choix(c: &str) -> impl Iterator<Item = &str> {
    c.split('|').map(|x| if let Some(r) = x.strip_prefix("==") { &x[..x.len() - r.len() - 1] } else { x.split('=').next().unwrap_or("") })
}

/// Blocs dont les sorties de donnée viennent de leur mémoire, pas de leurs entrées.
fn memoire(t: &str) -> bool {
    matches!(t, "repeter" | "bascule" | "jouer" | "lire" | "rang" | "l_retire")
}

pub fn compatibles(de: char, vers: char) -> bool {
    de == vers || matches!((de, vers), ('b', 'n') | ('n', 'b'))
}

/// Effets et blueprints qui jouent, « regle:Nom » ou « bp:id ».
#[derive(Default)]
pub struct EnCours {
    pub vus: HashMap<String, Instant>,
    /// Image précédente : ce qui a été vu depuis joue encore.
    pub avant: Option<Instant>,
}

impl EnCours {
    pub fn joue(&self, id: &str, plus: Duration) -> bool {
        self.vus.get(id).is_some_and(|v| self.avant.is_none_or(|a| *v + plus >= a))
    }
}

/// Ce que le moteur sait de cet instant.
pub struct Monde<'a> {
    pub t: Instant,
    pub etats: &'a HashSet<&'static str>,
    pub valeurs: &'a HashMap<&'static str, f32>,
    /// Dernier instant de chaque évènement.
    pub debut: &'a HashMap<&'static str, Instant>,
    pub boutons: &'a HashMap<(Cote, u16), Instant>,
    pub axes: &'a HashMap<(Cote, u8), f32>,
    pub effets: &'a EnCours,
    pub coeur: f32,
    pub cadence: f32,
    pub marque: &'a str,
    pub classe: &'a str,
    pub palette: &'a Palette,
    /// Essai en continu : secondes depuis son début. Le jeu est alors joué par `essai_*`.
    pub test: Option<f32>,
}

/// Pendant un essai, états et boutons vont et viennent, les valeurs vont de plein à vide et reviennent.
fn essai_etat(t: f32) -> bool {
    t.rem_euclid(5.0) < 4.0
}

pub fn essai_valeur(t: f32) -> f32 {
    (1.0 - 2.0 * (t / 8.0).fract()).abs()
}

/// Une animation à peindre, demandée par un blueprint.
pub struct Pose {
    pub regle: Regle,
    pub noeud: u32,
    pub debut: Instant,
    pub valeur: f32,
    pub opacite: f32,
}

pub enum Couche {
    /// LED par LED : couleur et opacité, None = transparent.
    Points(Box<[[Option<([f32; 3], f32)>; 20]; 2]>),
    Anim(Box<Pose>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum V {
    N(f32),
    C([f32; 3]),
    Rien,
}

impl V {
    fn n(self) -> f32 {
        match self {
            V::N(v) if v.is_finite() => v,
            _ => 0.0,
        }
    }
}

#[derive(Default)]
struct Etat {
    oui: Option<bool>,
    depuis: Option<Instant>,
    vu: Option<Instant>,
    n: f32,
    total: f32,
}

/// Mémoire d'un blueprint en marche.
#[derive(Default)]
pub struct Marche {
    lance: bool,
    vars: BTreeMap<String, f32>,
    listes: BTreeMap<String, Vec<f32>>,
    /// Dernière valeur donnée par le curseur : elle ne s'impose que quand il bouge.
    reglees: BTreeMap<String, f32>,
    etats: HashMap<u32, Etat>,
    /// Par bloc et par LED (40 = hors LED) : valeur, dernier calcul.
    lisse: HashMap<(u32, u8), (f32, Instant)>,
    /// Tours accomplis par les ondes, dont la vitesse peut varier.
    phases: HashMap<(u32, u8), (f32, Instant)>,
    /// Dernière impulsion de chaque sortie, pour l'éditeur.
    tops: HashMap<(u32, &'static str), Instant>,
    a_lancer: Vec<(u32, String)>,
    pub trop: bool,
    /// Valeurs imposées depuis l'éditeur, le temps d'un essai.
    pub forces: HashMap<u32, f32>,
    tirage: u32,
}

struct Calcul<'a> {
    bp: &'a Blueprint,
    m: &'a mut Marche,
    w: &'a Monde<'a>,
    genres: Vec<&'static Genre>,
    place: HashMap<u32, usize>,
    /// (bloc, entrée) → (bloc, sortie)
    amont: HashMap<(usize, &'static str), (usize, &'static str)>,
    /// (bloc, sortie d'action) → entrées
    aval: HashMap<(usize, &'static str), Vec<(usize, &'static str)>>,
    /// Blocs dont le résultat change d'une LED à l'autre.
    par_led: Vec<bool>,
    fixe: HashMap<(usize, &'static str), V>,
    local: HashMap<(usize, &'static str), V>,
    led: Option<(usize, u8)>,
}

impl Marche {
    fn retenir(&mut self, nom: String, v: f32) {
        if self.vars.len() < 200 || self.vars.contains_key(&nom) {
            self.vars.insert(nom, v);
        }
    }

    /// Clic sur « Lancer » d'un bloc dans l'éditeur.
    pub fn declencher(&mut self, noeud: u32, sortie: String) {
        self.a_lancer.push((noeud, sortie));
    }

    /// Fait avancer d'une image et rend ce qu'il faut peindre, du fond vers le dessus.
    pub fn avancer(&mut self, bp: &Blueprint, w: &Monde) -> Vec<Couche> {
        let Some(mut c) = Calcul::new(bp, self, w) else { return Vec::new() };
        c.actions();
        c.couches()
    }

    /// Pour l'éditeur : valeur de chaque sortie, sorties qui viennent de partir, variables.
    pub fn observer(&mut self, bp: &Blueprint, w: &Monde) -> Value {
        let recents: Vec<_> = self.tops.iter().filter(|(_, d)| w.t.duration_since(**d) < Duration::from_millis(350)).map(|((n, s), _)| format!("{n}.{s}")).collect();
        let Some(mut c) = Calcul::new(bp, self, w) else { return Value::Null };
        let mut v = serde_json::Map::new();
        for (i, g) in c.genres.clone().into_iter().enumerate() {
            for s in g.sorties.iter().filter(|s| s.2 != 'x') {
                let x = match c.sortie(i, s.0) {
                    V::N(x) if x.is_finite() => ((x * 1000.0).round() / 1000.0).into(),
                    V::C(x) => { let [r, g, b] = octets(x); format!("#{r:02x}{g:02x}{b:02x}").into() }
                    _ => Value::Null,
                };
                v.insert(format!("{}.{}", bp.noeuds[i].id, s.0), x);
            }
        }
        serde_json::json!({ "id": bp.id, "v": v, "tops": recents, "vars": self.vars, "listes": self.listes, "trop": self.trop })
    }
}

fn octets(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| v.round().clamp(0.0, 255.0) as u8)
}

fn hasard(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    (h ^ (h >> 13)) as f32 / u32::MAX as f32
}

impl<'a> Calcul<'a> {
    fn new(bp: &'a Blueprint, m: &'a mut Marche, w: &'a Monde<'a>) -> Option<Self> {
        let genres: Vec<_> = bp.noeuds.iter().map(|n| genre_de(&n.t)).collect::<Option<_>>()?;
        let place: HashMap<_, _> = bp.noeuds.iter().enumerate().map(|(i, n)| (n.id, i)).collect();
        let mut amont = HashMap::new();
        let mut aval: HashMap<_, Vec<_>> = HashMap::new();
        for l in &bp.liens {
            let (d, a) = (*place.get(&l.de.0)?, *place.get(&l.a.0)?);
            let s = genres[d].sorties.iter().find(|s| s.0 == l.de.1)?;
            let e = genres[a].entrees.iter().find(|e| e.0 == l.a.1)?;
            if s.2 == 'x' {
                aval.entry((d, s.0)).or_default().push((a, e.0));
            } else {
                amont.insert((a, e.0), (d, s.0));
            }
        }
        let mut par_led: Vec<_> = bp.noeuds.iter().map(|n| n.t == "led" || (n.t == "bruit" && n.nombre("led") > 0.5)).collect();
        loop {
            let mut change = false;
            for ((a, _), (d, _)) in &amont {
                if par_led[*d] && !par_led[*a] && !memoire(genres[*a].id) {
                    par_led[*a] = true;
                    change = true;
                }
            }
            if !change {
                break;
            }
        }
        m.etats.retain(|k, _| place.contains_key(k));
        m.lisse.retain(|k, _| place.contains_key(&k.0));
        m.phases.retain(|k, _| place.contains_key(&k.0));
        m.tops.retain(|k, _| place.contains_key(&k.0));
        Some(Self { bp, m, w, genres, place, amont, aval, par_led, fixe: HashMap::new(), local: HashMap::new(), led: None })
    }

    fn entree(&mut self, i: usize, e: &'static str) -> V {
        if let Some((d, s)) = self.amont.get(&(i, e)).copied() {
            return self.sortie(d, s);
        }
        let n = &self.bp.noeuds[i];
        if self.genres[i].entrees.iter().any(|x| x.0 == e && x.2 == 'c') {
            return couleur(n.texte(e)).map_or(V::Rien, |c| V::C(c.rgb(self.w.palette).map(f32::from)));
        }
        V::N(n.nombre(e))
    }

    fn n(&mut self, i: usize, e: &'static str) -> f32 {
        self.entree(i, e).n()
    }

    fn oui(&mut self, i: usize, e: &'static str) -> bool {
        self.n(i, e) > 0.5
    }

    fn c(&mut self, i: usize, e: &'static str) -> [f32; 3] {
        match self.entree(i, e) {
            V::C(c) => c,
            _ => [0.0; 3],
        }
    }

    fn sortie(&mut self, i: usize, s: &'static str) -> V {
        let l = self.par_led[i] && self.led.is_some();
        let garde = if l { &self.local } else { &self.fixe };
        if let Some(v) = garde.get(&(i, s)) {
            return *v;
        }
        let v = self.calculer(i, s);
        if l { &mut self.local } else { &mut self.fixe }.insert((i, s), v);
        v
    }

    /// Mémoire séparée pour chaque LED, seulement si le bloc dépend de la LED.
    fn cle(&self, i: usize) -> (u32, u8) {
        let l = self.led.filter(|_| self.par_led[i]).map_or(40, |(c, l)| c as u8 * 20 + l);
        (self.bp.noeuds[i].id, l)
    }

    fn phase(&mut self, i: usize, hz: f32) -> f32 {
        // Les LED restent en phase entre elles, sauf si leur vitesse diffère.
        let propre = self.amont.get(&(i, "hz")).is_some_and(|(d, _)| self.par_led[*d]);
        let (cle, t) = (if propre { self.cle(i) } else { (self.bp.noeuds[i].id, 40) }, self.w.t);
        let p = self.m.phases.entry(cle).or_insert((0.0, t));
        p.0 = (p.0 + t.saturating_duration_since(p.1).as_secs_f32() * hz.clamp(0.0, 25.0)) % 65_536.0;
        p.1 = t;
        p.0
    }

    fn calculer(&mut self, i: usize, s: &'static str) -> V {
        let n = &self.bp.noeuds[i];
        let w = self.w;
        let t = w.t;
        let b = |b: bool| V::N(b as u8 as f32);
        match n.t.as_str() {
            "etat" | "encours" | "valeur" | "mesure" | "marque" | "vaisseau" if s == "r" && self.m.forces.contains_key(&n.id) => V::N(self.m.forces[&n.id]),
            "bouton" if w.test.is_some_and(|t| t.rem_euclid(2.0) < 0.4) => b(true),
            "etat" | "encours" if w.test.is_some() => b(w.test.is_some_and(essai_etat)),
            "valeur" if w.test.is_some() => if s == "la" { b(true) } else { V::N(w.test.map_or(0.0, essai_valeur)) },
            "mesure" if w.test.is_some() => V::N(if n.texte("quoi") == "coeur" { 1.25 } else { 8.0 }),
            "marque" | "vaisseau" if w.test.is_some() => b(true),
            "axe" => {
                let brut = if let Some(f) = self.m.forces.get(&n.id) { *f } else if let Some(t) = w.test { essai_valeur(t) } else {
                    // Débranché ou pas encore appris : au centre.
                    n.axe().and_then(|a| w.axes.get(&a)).copied().unwrap_or(0.5)
                };
                let v = if n.nombre("inv") > 0.5 { 1.0 - brut } else { brut };
                if s == "r" {
                    V::N(v)
                } else {
                    let (x, m) = (v * 2.0 - 1.0, self.n(i, "m").clamp(0.0, 0.95));
                    V::N(x.signum() * ((x.abs() - m) / (1.0 - m)).max(0.0))
                }
            }
            "chapeau" => {
                let k = match s { "th" => 0, "td" => 1, "tb" => 2, _ => 3 };
                b(w.test.map_or_else(|| w.boutons.contains_key(&(n.stick(), CHAPEAU + k)), |t| t.rem_euclid(4.0) as u16 == k))
            }
            // Entre deux crans, aucun n'est enfoncé : on garde le dernier.
            "cran" => V::N(match w.test {
                Some(t) => (t / 2.0).floor().rem_euclid(4.0) + 1.0,
                None => CRANS.zip(1u8..).find(|(c, _)| w.boutons.contains_key(&(n.stick(), *c))).map_or_else(|| self.m.etats.get(&n.id).map_or(0.0, |e| e.n), |(_, k)| k as f32),
            }),
            "rang" => {
                let nb = self.n(i, "n").round().clamp(1.0, 200.0);
                V::N(self.m.etats.get(&n.id).map_or(1.0, |e| e.n + 1.0).min(nb))
            }
            "parmi" | "parmi_c" => {
                let k = self.n(i, "i").round().clamp(1.0, 8.0) as usize - 1;
                self.entree(i, ["v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8"][k])
            }
            "l_retire" => V::N(self.m.etats.get(&n.id).map_or(0.0, |e| e.n)),
            "l_lit" => {
                let (k, x) = (self.n(i, "i").round(), self.n(i, "x"));
                let l = self.m.listes.get(n.texte("liste")).map_or(&[][..], |l| l);
                match s {
                    "n" => V::N(l.len() as f32),
                    "la" => b(l.iter().any(|v| (v - x).abs() < 0.01)),
                    _ => V::N(if k >= 1.0 { l.get(k as usize - 1).copied().unwrap_or(0.0) } else { 0.0 }),
                }
            }
            "bouton" => b(self.m.forces.contains_key(&n.id) || n.bouton().is_some_and(|x| w.boutons.contains_key(&x))),
            "encours" => {
                let plus = Duration::from_secs_f32(self.n(i, "s").clamp(0.0, 60.0));
                b(w.effets.joue(n.texte("effet"), plus))
            }
            "etat" => b(w.etats.contains(n.texte("signal"))),
            "valeur" => {
                let v = w.valeurs.get(n.texte("signal"));
                if s == "la" { b(v.is_some() || self.m.forces.contains_key(&n.id)) } else { V::N(v.copied().unwrap_or(0.0)) }
            }
            "mesure" => V::N(if n.texte("quoi") == "coeur" { w.coeur / 60.0 } else { w.cadence }),
            "marque" => b(w.marque == n.texte("code")),
            "vaisseau" => {
                let x = n.texte("texte").trim().to_lowercase().replace(' ', "_");
                b(!x.is_empty() && w.classe.to_lowercase().contains(&x))
            }
            "et" => b(self.oui(i, "a") && self.oui(i, "b") && self.oui(i, "c")),
            "ou" => b(self.oui(i, "a") || self.oui(i, "b") || self.oui(i, "c")),
            "non" => b(!self.oui(i, "a")),
            "compare" => {
                let (x, y) = (self.n(i, "a"), self.n(i, "b"));
                b(match n.texte("op") {
                    "<" => x < y,
                    ">" => x > y,
                    _ => (x - y).abs() < 0.01,
                })
            }
            "choisir" | "choisir_c" => {
                let e = if self.oui(i, "si") { "a" } else { "b" };
                self.entree(i, e)
            }
            "repeter" => V::N(self.m.etats.get(&n.id).map_or(0.0, |e| e.n)),
            "bascule" => b(self.m.etats.get(&n.id).is_some_and(|e| e.oui == Some(true))),
            "jouer" => b(self.m.etats.get(&n.id).is_some_and(|e| e.depuis.is_some())),
            "lire" => V::N(self.m.vars.get(n.texte("var")).copied().unwrap_or(0.0)),
            "calcul" => {
                let (x, y) = (self.n(i, "a"), self.n(i, "b"));
                V::N(match n.texte("op") {
                    "-" => x - y,
                    "*" => x * y,
                    "/" if y == 0.0 => 0.0,
                    "/" => x / y,
                    "min" => x.min(y),
                    "max" => x.max(y),
                    "%" if y == 0.0 => 0.0,
                    "%" => x.rem_euclid(y),
                    "^" => x.powf(y),
                    _ => x + y,
                })
            }
            "fonction" => {
                let x = self.n(i, "a");
                V::N(match n.texte("op") {
                    "abs" => x.abs(),
                    "arrondi" => x.round(),
                    "bas" => x.floor(),
                    "racine" => x.max(0.0).sqrt(),
                    "doux" => { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
                    "sin" => (x * TAU).sin(),
                    "fract" => x.rem_euclid(1.0),
                    _ => 1.0 - x,
                })
            }
            "plage" => {
                let [x, a0, a1, b0, b1] = ["a", "a0", "a1", "b0", "b1"].map(|e| self.n(i, e));
                let k = if a1 == a0 { (x >= a1) as u8 as f32 } else { ((x - a0) / (a1 - a0)).clamp(0.0, 1.0) };
                V::N(b0 + (b1 - b0) * k)
            }
            "lisser" => {
                let (x, s) = (self.n(i, "a"), self.n(i, "s").max(0.001));
                let e = self.m.lisse.entry(self.cle(i)).or_insert((x, t));
                e.0 += (x - e.0) * (1.0 - (-t.saturating_duration_since(e.1).as_secs_f32() * 3.0 / s).exp());
                e.1 = t;
                V::N(e.0)
            }
            "onde" => {
                let (hz, d) = (self.n(i, "hz"), self.n(i, "d"));
                let p = (self.phase(i, hz) - d).rem_euclid(1.0);
                V::N(match n.texte("forme") {
                    "triangle" => 1.0 - (p * 2.0 - 1.0).abs(),
                    "monte" => p,
                    "descend" => 1.0 - p,
                    "carre" => (p < 0.5) as u8 as f32,
                    _ => 0.5 - 0.5 * (p * TAU).cos(),
                })
            }
            "bruit" => {
                let hz = self.n(i, "hz");
                let p = self.phase(i, hz);
                let g = n.id * 64 + self.cle(i).1 as u32;
                let (x, y) = (hasard(g, p as u32), hasard(g, p as u32 + 1));
                V::N(x + (y - x) * p.fract())
            }
            "chrono" => {
                let si = self.oui(i, "si");
                let e = self.m.lisse.entry(self.cle(i)).or_insert((0.0, t));
                e.0 = if si { e.0 + t.saturating_duration_since(e.1).as_secs_f32() } else { 0.0 };
                e.1 = t;
                V::N(e.0)
            }
            "couleur" => couleur(n.texte("c")).map_or(V::Rien, |c| V::C(c.rgb(w.palette).map(f32::from))),
            "melange" => {
                let (x, y, k) = (self.c(i, "a"), self.c(i, "b"), self.n(i, "k").clamp(0.0, 1.0));
                V::C(std::array::from_fn(|j| x[j] + (y[j] - x[j]) * k))
            }
            "teinte" => {
                let (h, s, v) = (self.n(i, "h").rem_euclid(1.0) * 6.0, self.n(i, "s").clamp(0.0, 1.0), self.n(i, "v").clamp(0.0, 1.0));
                V::C([5.0, 3.0, 1.0].map(|d: f32| {
                    let k = (d + h) % 6.0;
                    255.0 * v * (1.0 - s * k.min(4.0 - k).clamp(0.0, 1.0))
                }))
            }
            "intensite" => {
                let k = self.n(i, "k").clamp(0.0, 1.0);
                V::C(self.c(i, "c").map(|v| v * k))
            }
            "led" => {
                let (cote, l) = self.led.unwrap_or((0, ANNEAU[0]));
                let (x, y) = position(l);
                let (dx, dy) = (x - 200.0, y - 400.0);
                match s {
                    "tour" => V::N((dx.atan2(-dy) / TAU).rem_euclid(1.0)),
                    "x" => V::N(((x - 47.0) / 306.0).clamp(0.0, 1.0)),
                    "y" => V::N(((y - 66.0) / 407.0).clamp(0.0, 1.0)),
                    "d" => b(cote == 1),
                    _ => V::N(((dx * dx + dy * dy).sqrt() / 334.0).min(1.0)),
                }
            }
            _ => V::N(0.0),
        }
    }

    fn part(&mut self, file: &mut Vec<(usize, &'static str)>, i: usize, s: &'static str) {
        self.m.tops.insert((self.bp.noeuds[i].id, s), self.w.t);
        if let Some(l) = self.aval.get(&(i, s)) {
            // La file se vide par la fin : on empile à l'envers pour garder l'ordre des fils.
            file.extend(l.iter().rev());
        }
    }

    /// Une variable suit le fil branché sur elle ; sinon elle part de son curseur, puis les actions la changent.
    fn variables(&mut self) {
        let (mut fils, mut curseurs) = (BTreeMap::new(), BTreeMap::new());
        for (i, n) in self.bp.noeuds.iter().enumerate().filter(|(_, n)| n.t == "lire") {
            let nom = n.texte("var").to_owned();
            if self.amont.contains_key(&(i, "v")) {
                fils.entry(nom).or_insert(i);
            } else if n.p.contains_key("v") {
                curseurs.entry(nom).or_insert(n.nombre("v"));
            }
        }
        curseurs.retain(|k, _| !fils.contains_key(k));
        self.m.reglees.retain(|k, _| curseurs.contains_key(k));
        for (k, v) in curseurs {
            if self.m.reglees.insert(k.clone(), v) != Some(v) {
                self.m.retenir(k, v);
            }
        }
        // Tous les fils sont lus avant d'écrire : l'ordre des blocs ne compte pas.
        let suivies: Vec<_> = fils.into_iter().map(|(k, i)| (k, self.n(i, "v"))).collect();
        for (k, v) in suivies {
            self.m.retenir(k, v);
        }
        self.fixe.clear();
    }

    /// Évènements de cette image, attentes terminées, puis tout ce qu'ils entraînent.
    fn actions(&mut self) {
        let t = self.w.t;
        let mut file = Vec::new();
        let neuf = !std::mem::replace(&mut self.m.lance, true);
        self.m.trop = false;
        self.variables();
        for (id, s) in std::mem::take(&mut self.m.a_lancer) {
            if let Some(i) = self.place.get(&id).copied() {
                if let Some(s) = self.genres[i].sorties.iter().find(|x| x.0 == s && x.2 == 'x') {
                    self.part(&mut file, i, s.0);
                    self.vider(&mut file);
                }
            }
        }
        for i in 0..self.genres.len() {
            let n = &self.bp.noeuds[i];
            let mut top: Option<&'static str> = None;
            match n.t.as_str() {
                "lancement" if neuf => top = Some("go"),
                "evt" if self.w.test.is_some() => {
                    // Un évènement toutes les 2 secondes.
                    let k = self.w.test.map_or(0.0, |t| (t / 2.0).floor() + 1.0);
                    let e = self.m.etats.entry(n.id).or_default();
                    if e.n != k {
                        e.n = k;
                        top = Some("go");
                    }
                }
                "evt" => {
                    let d = self.w.debut.get(n.texte("signal")).copied();
                    let connu = self.m.etats.contains_key(&n.id);
                    let e = self.m.etats.entry(n.id).or_default();
                    if d != e.vu {
                        e.vu = d;
                        // Au premier passage, un évènement déjà ancien ne compte pas.
                        if d.is_some_and(|d| connu || t.duration_since(d) < Duration::from_millis(40)) {
                            top = Some("go");
                        }
                    }
                }
                "debut" | "front" | "bouton" | "encours" => {
                    let v = match n.t.as_str() {
                        "debut" if self.w.test.is_some() => self.w.test.is_some_and(essai_etat),
                        "debut" => self.w.etats.contains(n.texte("signal")),
                        "bouton" => self.sortie(i, "tenu").n() > 0.5,
                        "encours" => self.sortie(i, "r").n() > 0.5,
                        _ => self.oui(i, "si"),
                    };
                    let e = self.m.etats.entry(n.id).or_default();
                    if e.oui.replace(v).is_some_and(|a| a != v) {
                        top = Some(if v { "go" } else { "fin" });
                    }
                }
                "chapeau" => {
                    let v = ["th", "td", "tb", "tg"].map(|s| self.sortie(i, s).n() > 0.5);
                    let bits = v.iter().enumerate().map(|(k, v)| (*v as u8) << k).sum::<u8>();
                    let e = self.m.etats.entry(n.id).or_default();
                    let avant = std::mem::replace(&mut e.n, bits as f32) as u8;
                    let connu = e.oui.replace(true).is_some();
                    for (_, s) in ["h", "d", "b", "g"].into_iter().enumerate().filter(|(k, _)| connu && (bits & !avant) >> k & 1 == 1) {
                        self.fixe.clear();
                        self.part(&mut file, i, s);
                        self.vider(&mut file);
                    }
                }
                "cran" => {
                    let v = self.sortie(i, "r").n();
                    let e = self.m.etats.entry(n.id).or_default();
                    // La première position lue n'est pas un changement.
                    if std::mem::replace(&mut e.n, v) != v && e.oui.is_some() {
                        top = Some("go");
                    }
                    if v > 0.0 {
                        e.oui = Some(true);
                    }
                }
                "chaque" => {
                    let (si, s) = (self.oui(i, "si"), self.n(i, "s").max(0.02));
                    let e = self.m.etats.entry(n.id).or_default();
                    if !si {
                        e.depuis = None;
                    } else if e.depuis.is_none_or(|d| t.duration_since(d).as_secs_f32() >= s) {
                        // Garde le rythme malgré l'écart entre deux images.
                        let pas = Duration::from_secs_f32(s.min(86_400.0));
                        e.depuis = Some(e.depuis.map(|d| d + pas).filter(|d| t.duration_since(*d) < pas).unwrap_or(t));
                        top = Some("go");
                    }
                }
                "attendre" => {
                    if let Some(e) = self.m.etats.get_mut(&n.id).filter(|e| e.depuis.is_some_and(|d| t.duration_since(d).as_secs_f32() >= e.total)) {
                        e.depuis = None;
                        top = Some("go");
                    }
                }
                "jouer" => {
                    if let Some(e) = self.m.etats.get_mut(&n.id).filter(|e| e.depuis.is_some_and(|d| t.duration_since(d).as_secs_f32() >= e.total)) {
                        e.depuis = None;
                        top = Some("fin");
                    }
                }
                "repeter" => {
                    let s = self.n(i, "s").clamp(0.0, 3600.0);
                    if let Some(e) = self.m.etats.get_mut(&n.id) {
                        if e.depuis.is_some_and(|d| e.n < 1.0 || t.duration_since(d).as_secs_f32() >= s) {
                            if e.n < e.total {
                                e.n += 1.0;
                                e.depuis = Some(t);
                                top = Some("tour");
                            } else {
                                e.depuis = None;
                                top = Some("fin");
                            }
                        }
                    }
                }
                // À tenir à jour même quand personne ne le lit.
                "chrono" => { self.sortie(i, "r"); }
                _ => {}
            }
            if let Some(s) = top {
                self.fixe.clear();
                self.part(&mut file, i, s);
                self.vider(&mut file);
            }
        }
    }

    fn vider(&mut self, file: &mut Vec<(usize, &'static str)>) {
        let mut pas = 0;
        while let Some((i, e)) = file.pop() {
            pas += 1;
            if pas > 1000 {
                // Boucle d'actions sans attente : on coupe plutôt que de bloquer les LED.
                self.m.trop = true;
                file.clear();
                return;
            }
            self.agir(file, i, e);
        }
        self.fixe.clear();
    }

    fn agir(&mut self, file: &mut Vec<(usize, &'static str)>, i: usize, e: &'static str) {
        let n = &self.bp.noeuds[i];
        let (id, t) = (n.id, self.w.t);
        match n.t.as_str() {
            "branche" => {
                let s = if self.oui(i, "si") { "vrai" } else { "faux" };
                self.part(file, i, s);
            }
            "sequence" => {
                for s in ["4", "3", "2", "1"] {
                    self.part(file, i, s);
                }
            }
            "attendre" => {
                let s = self.n(i, "s").clamp(0.0, 86_400.0);
                let x = self.m.etats.entry(id).or_default();
                if x.depuis.is_none() {
                    x.depuis = Some(t);
                    x.total = s;
                }
            }
            "repeter" => {
                let n = self.n(i, "n").floor().clamp(0.0, 10_000.0);
                let x = self.m.etats.entry(id).or_default();
                x.depuis = Some(t);
                x.n = 0.0;
                x.total = n;
            }
            "bascule" => {
                let x = self.m.etats.entry(id).or_default();
                let a = x.oui != Some(true);
                x.oui = Some(a);
                self.fixe.clear();
                self.part(file, i, if a { "a" } else { "b" });
            }
            "limite" => {
                let s = self.n(i, "s");
                let x = self.m.etats.entry(id).or_default();
                if x.depuis.is_none_or(|d| t.duration_since(d).as_secs_f32() >= s) {
                    x.depuis = Some(t);
                    self.part(file, i, "go");
                }
            }
            "hasard" => {
                let k = self.n(i, "k");
                self.m.tirage = self.m.tirage.wrapping_add(1);
                let g = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
                self.part(file, i, if hasard(self.m.tirage, g) < k { "a" } else { "b" });
            }
            "aiguille" => {
                let k = self.n(i, "i").round();
                if (1.0..=8.0).contains(&k) {
                    self.part(file, i, ["1", "2", "3", "4", "5", "6", "7", "8"][k as usize - 1]);
                }
            }
            "rang" => {
                let nb = self.n(i, "n").round().clamp(1.0, 200.0);
                let tour = n.nombre("tour") > 0.5;
                let x = self.m.etats.entry(id).or_default();
                let avant = x.n.min(nb - 1.0);
                x.n = match e {
                    "zero" => 0.0,
                    "plus" if avant + 1.0 >= nb => if tour { 0.0 } else { avant },
                    "plus" => avant + 1.0,
                    _ if avant < 1.0 => if tour { nb - 1.0 } else { 0.0 },
                    _ => avant - 1.0,
                };
                let change = x.n != avant;
                self.fixe.clear();
                if change {
                    self.part(file, i, "go");
                }
            }
            "l_ajoute" => {
                let v = self.n(i, "v");
                let nom = n.texte("liste");
                if self.m.listes.len() < 50 || self.m.listes.contains_key(nom) {
                    let l = self.m.listes.entry(nom.to_owned()).or_default();
                    if l.len() < 200 {
                        l.insert(if n.texte("ou") == "debut" { 0 } else { l.len() }, v);
                    }
                }
                self.fixe.clear();
                self.part(file, i, "go");
            }
            "l_retire" => {
                let ou = n.texte("ou");
                let v = self.m.listes.get_mut(n.texte("liste")).and_then(|l| match ou {
                    "tout" => { l.clear(); None }
                    "fin" => l.pop(),
                    _ => (!l.is_empty()).then(|| l.remove(0)),
                });
                if let Some(v) = v {
                    self.m.etats.entry(id).or_default().n = v;
                }
                self.fixe.clear();
                self.part(file, i, "go");
            }
            "mettre" | "ajouter" => {
                let v = self.n(i, "v");
                let nom = n.texte("var").to_owned();
                let v = if n.t == "ajouter" {
                    let (min, max) = (self.n(i, "min"), self.n(i, "max"));
                    (self.m.vars.get(&nom).unwrap_or(&0.0) + v).min(max).max(min)
                } else {
                    v
                };
                self.m.retenir(nom, v);
                self.fixe.clear();
                self.part(file, i, "go");
            }
            "jouer" => {
                let s = self.n(i, "s").clamp(0.02, 3600.0);
                let x = self.m.etats.entry(id).or_default();
                x.depuis = (e == "go").then_some(t);
                x.total = s;
                self.fixe.clear();
            }
            _ => {}
        }
    }

    fn couches(&mut self) -> Vec<Couche> {
        let mut l: Vec<usize> = (0..self.genres.len()).filter(|i| matches!(self.genres[*i].id, "allumer" | "animer" | "jouer")).collect();
        l.sort_by_key(|i| (self.bp.noeuds[*i].nombre("ordre") as i32, self.bp.noeuds[*i].id));
        l.into_iter().filter_map(|i| if self.genres[i].id == "allumer" { self.points(i) } else { self.pose(i) }).collect()
    }

    fn points(&mut self, i: usize) -> Option<Couche> {
        let n = &self.bp.noeuds[i];
        let mut p = Box::new([[None; 20]; 2]);
        for (k, cote) in [Cote::Gauche, Cote::Droite].into_iter().enumerate() {
            if !n.cote().contient(cote) {
                continue;
            }
            let appuyes: Vec<u8> = self.w.boutons.keys().filter(|b| b.0 == cote).filter_map(|b| crate::entrees::led_du_bouton(b.1)).collect();
            for led in leds(&n.zones(), &appuyes) {
                self.led = Some((k, led));
                self.local.clear();
                if self.oui(i, "si") {
                    p[k][led as usize] = Some((self.c(i, "c"), self.n(i, "o").clamp(0.0, 1.0)));
                }
            }
        }
        self.led = None;
        Some(Couche::Points(p))
    }

    fn pose(&mut self, i: usize) -> Option<Couche> {
        let n = &self.bp.noeuds[i];
        let t = self.w.t;
        let (debut, duree) = if n.t == "jouer" {
            let e = self.m.etats.get(&n.id)?;
            (e.depuis?, (e.total * 1000.0) as u32)
        } else {
            let si = self.oui(i, "si");
            let e = self.m.etats.entry(n.id).or_default();
            if !si {
                e.depuis = None;
                return None;
            }
            (*e.depuis.get_or_insert(t), 0)
        };
        let couleurs: Vec<_> = ["c1", "c2", "c3"].into_iter().filter_map(|c| match self.entree(i, c) {
            V::C(c) => Some(Couleur::Fixe(octets(c))),
            _ => None,
        }).collect();
        let anim = n.texte("anim").to_owned();
        let suit = self.amont.contains_key(&(i, "v")) || matches!(anim.as_str(), "jauge" | "remplissage" | "degrade" | "rebours");
        Some(Couche::Anim(Box::new(Pose {
            regle: Regle {
                nom: String::new(),
                page: String::new(),
                actif: true,
                quand: String::new(),
                si: Vec::new(),
                valeur: if suit { "fil".into() } else { String::new() },
                anim,
                cote: n.cote(),
                zones: n.zones(),
                couleurs,
                vitesse: self.n(i, "hz").clamp(0.0, 25.0),
                duree,
                priorite: 0,
            },
            noeud: n.id,
            debut,
            valeur: self.n(i, "v").clamp(0.0, 1.0),
            opacite: self.n(i, "o").clamp(0.0, 1.0),
        })))
    }
}

pub fn anim_d_origine(a: &str) -> bool {
    ANIMS.iter().any(|x| x.0 == a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, moteur::{Moteur, Suivi}, signaux::Signaux, usb::Image};

    fn modeles() -> Vec<Blueprint> {
        serde_json::from_str(include_str!("modeles.json")).unwrap()
    }

    fn bp(noeuds: Value, liens: Value) -> Blueprint {
        serde_json::from_value(serde_json::json!({ "id": "a", "nom": "essai", "actif": true, "priorite": 50, "noeuds": noeuds, "liens": liens })).unwrap()
    }

    fn n(id: u32, t: &str, p: Value) -> Value {
        serde_json::json!({ "id": id, "t": t, "x": 0, "y": 0, "p": p })
    }

    fn l(d: u32, s: &str, a: u32, e: &str) -> Value {
        serde_json::json!({ "de": [d, s], "a": [a, e] })
    }

    fn moteur(b: Blueprint) -> (Moteur, Instant) {
        let mut c = Config::defaut();
        c.regles.clear();
        c.luminosite = 1.0;
        c.blueprints = vec![b];
        c.verifier().unwrap();
        let t = Instant::now();
        let mut m = Moteur::new(c);
        m.trame(Some(Signaux::default()), t);
        m.images(t);
        (m, t)
    }

    fn ms(t: Instant, x: u64) -> Instant {
        t + Duration::from_millis(x)
    }

    fn eclaire(i: &[Image; 2]) -> bool {
        i.iter().any(|i| i.values().any(|c| *c != [0; 3]))
    }

    #[test]
    fn catalogue_coherent() {
        for g in GENRES {
            assert_eq!(GENRES.iter().filter(|x| x.id == g.id).count(), 1, "{}", g.id);
            // Un bloc tout juste posé doit être valide.
            bp(serde_json::json!([n(1, g.id, serde_json::json!({}))]), serde_json::json!([])).verifier(&anim_d_origine).unwrap();
        }
        let c: Vec<_> = choix("<=petit|==égal|+=A + B").collect();
        assert_eq!(c, ["<", "=", "+"]);
    }

    #[test]
    fn modeles_valides_et_visibles() {
        for b in modeles() {
            let nom = b.nom.clone();
            let bouton = (Cote::Droite, 5);
            let mut b = b;
            for x in b.noeuds.iter_mut().filter(|x| x.t == "bouton") {
                x.p.insert("b".into(), serde_json::to_value(bouton).unwrap());
            }
            let (mut m, t) = moteur(b);
            let mut s = Signaux::default();
            s.etats.extend(["aux_commandes", "alerte_missile", "tir"]);
            s.valeurs.insert("bouclier", 0.5);
            s.evts.push("degat_coque");
            m.trame(Some(s), ms(t, 20));
            m.bouton(bouton, true, ms(t, 20));
            assert!((1..60).any(|k| eclaire(&m.images(ms(t, 20 + k * 20)).0)), "{nom} n'allume rien");
        }
    }

    fn vars(m: &Moteur, k: &str) -> f64 {
        m.observation["vars"][k].as_f64().unwrap_or(-1.0)
    }

    fn regarde(m: &mut Moteur, t: Instant) {
        m.suivre(Some(Suivi { id: "a".into(), ..Default::default() }), t);
        m.images(t);
    }

    #[test]
    fn axe_chapeau_et_selecteur() {
        use crate::entrees::Geste;
        let j = serde_json::json!([
            n(1, "axe", serde_json::json!({ "a": ["droite", 2] })), n(2, "lire", serde_json::json!({ "var": "pos" })), n(3, "lire", serde_json::json!({ "var": "centre" })),
            n(4, "cran", serde_json::json!({ "cote": "gauche" })), n(5, "lire", serde_json::json!({ "var": "cran" })),
            n(6, "ajouter", serde_json::json!({ "var": "change" })),
            n(7, "chapeau", serde_json::json!({})), n(8, "ajouter", serde_json::json!({ "var": "haut" })), n(9, "ajouter", serde_json::json!({ "var": "droite" })),
        ]);
        let (mut m, t) = moteur(bp(j, serde_json::json!([l(1, "r", 2, "v"), l(1, "c", 3, "v"), l(4, "r", 5, "v"), l(4, "go", 6, "go"), l(7, "h", 8, "go"), l(7, "d", 9, "go")])));
        let (g, d) = (Cote::Gauche, Cote::Droite);
        regarde(&mut m, ms(t, 20));
        assert_eq!((vars(&m, "pos"), vars(&m, "centre"), vars(&m, "cran")), (0.5, 0.0, 0.0), "débranché : au centre");
        m.geste(g, Geste::Deja(22), ms(t, 30));
        m.geste(d, Geste::Axe(2, 1.0), ms(t, 30));
        regarde(&mut m, ms(t, 40));
        assert_eq!((vars(&m, "pos"), vars(&m, "centre"), vars(&m, "cran"), vars(&m, "change")), (1.0, 1.0, 3.0, -1.0), "cran connu dès le départ, sans évènement");
        m.geste(g, Geste::Bouton(22, false), ms(t, 50));
        m.geste(d, Geste::Axe(2, 0.51), ms(t, 50));
        regarde(&mut m, ms(t, 60));
        assert_eq!((vars(&m, "cran"), vars(&m, "centre")), (3.0, 0.0), "entre deux crans, puis dans la zone morte");
        m.geste(g, Geste::Bouton(23, true), ms(t, 70));
        for x in crate::entrees::chapeau(true, -1).into_iter().chain(crate::entrees::chapeau(false, 1)) {
            m.geste(d, x, ms(t, 70));
        }
        regarde(&mut m, ms(t, 80));
        regarde(&mut m, ms(t, 100));
        assert_eq!((vars(&m, "cran"), vars(&m, "change"), vars(&m, "haut"), vars(&m, "droite")), (4.0, 1.0, 1.0, 1.0), "une diagonale fait les deux");
        m.geste(d, Geste::Parti, ms(t, 110));
        regarde(&mut m, ms(t, 120));
        assert_eq!(vars(&m, "pos"), 0.5);
    }

    #[test]
    fn molette_et_listes() {
        let j = serde_json::json!([
            n(1, "bouton", serde_json::json!({ "b": ["droite", 10] })), n(2, "bouton", serde_json::json!({ "b": ["droite", 9] })),
            n(3, "rang", serde_json::json!({ "n": 3 })), n(4, "parmi", serde_json::json!({ "v1": 10, "v2": 20, "v3": 30 })), n(5, "lire", serde_json::json!({ "var": "choix" })),
            n(6, "l_ajoute", serde_json::json!({ "liste": "vus" })), n(7, "l_lit", serde_json::json!({ "liste": "vus", "x": 20 })), n(8, "lire", serde_json::json!({ "var": "combien" })),
            n(9, "aiguille", serde_json::json!({})), n(10, "l_retire", serde_json::json!({ "liste": "vus" })), n(11, "lire", serde_json::json!({ "var": "retire" })), n(12, "lire", serde_json::json!({ "var": "contient" })),
        ]);
        let (mut m, t) = moteur(bp(j, serde_json::json!([
            l(1, "go", 3, "plus"), l(2, "go", 3, "moins"), l(3, "r", 4, "i"), l(4, "r", 5, "v"), l(3, "go", 6, "go"), l(4, "r", 6, "v"), l(7, "n", 8, "v"), l(7, "la", 12, "v"),
            // Revenu à la place 1 : retire le plus ancien.
            l(6, "go", 9, "go"), l(3, "r", 9, "i"), l(9, "1", 10, "go"), l(10, "v", 11, "v"),
        ])));
        let mut x = 0;
        let mut tourne = |m: &mut Moteur, b: u16| {
            x += 100;
            m.bouton((Cote::Droite, b), true, ms(t, x));
            regarde(m, ms(t, x + 20));
            m.bouton((Cote::Droite, b), false, ms(t, x + 40));
            regarde(m, ms(t, x + 60));
            regarde(m, ms(t, x + 80));
            (vars(m, "choix"), vars(m, "combien"))
        };
        assert_eq!([10, 10].map(|b| tourne(&mut m, b)), [(20.0, 1.0), (30.0, 2.0)]);
        assert_eq!(vars(&m, "contient"), 1.0);
        assert_eq!(tourne(&mut m, 10), (10.0, 2.0), "revient au début ; un ajouté, un retiré");
        assert_eq!((vars(&m, "retire"), vars(&m, "contient")), (20.0, 0.0));
        assert_eq!(tourne(&mut m, 9), (30.0, 3.0), "avant la première, la dernière");
        assert_eq!(m.observation["listes"]["vus"], serde_json::json!([30.0, 10.0, 30.0]));
    }

    #[test]
    fn refuse_les_mauvais_fils() {
        let j = |v: Vec<Value>| Value::Array(v);
        let vide = || serde_json::json!({});
        let faux = |a, b| bp(a, b).verifier(&anim_d_origine).unwrap_err();
        assert!(faux(j(vec![n(1, "non", vide()), n(2, "non", vide())]), j(vec![l(1, "r", 2, "a"), l(2, "r", 1, "a")])).contains("en rond"));
        assert!(faux(j(vec![n(1, "couleur", vide()), n(2, "non", vide())]), j(vec![l(1, "r", 2, "a")])).contains("ne vont pas"));
        assert!(faux(j(vec![n(1, "etat", vide()), n(2, "non", vide())]), j(vec![l(1, "r", 2, "a"), l(1, "r", 2, "a")])).contains("deux fils"));
        assert!(faux(j(vec![n(1, "etat", serde_json::json!({ "signal": "rien" }))]), j(vec![])).contains("invalide"));
        assert!(faux(j(vec![n(1, "etat", vide())]), j(vec![l(1, "r", 9, "a")])).contains("débranché"));
        // La sortie gardée en mémoire d'une bascule peut revenir vers elle.
        bp(j(vec![n(1, "bascule", vide()), n(2, "front", vide())]), j(vec![l(1, "r", 2, "si"), l(2, "go", 1, "go")])).verifier(&anim_d_origine).unwrap();
    }

    #[test]
    fn evenement_attente_et_animation() {
        let (mut m, t) = moteur(bp(
            serde_json::json!([n(1, "evt", serde_json::json!({ "signal": "degat_coque" })), n(2, "attendre", serde_json::json!({ "s": 0.5 })),
                n(3, "jouer", serde_json::json!({ "anim": "fixe", "c1": "#ffffff", "s": 0.3 }))]),
            serde_json::json!([l(1, "go", 2, "go"), l(2, "go", 3, "go")]),
        ));
        m.evenement("degat_coque", ms(t, 100));
        assert!(!eclaire(&m.images(ms(t, 100)).0));
        assert!(!eclaire(&m.images(ms(t, 550)).0));
        assert!(eclaire(&m.images(ms(t, 610)).0));
        assert!(eclaire(&m.images(ms(t, 800)).0));
        assert!(!eclaire(&m.images(ms(t, 930)).0));
        assert!(!eclaire(&m.images(ms(t, 2000)).0), "un seul départ par évènement");
    }

    #[test]
    fn repete_et_compte() {
        let (mut m, t) = moteur(bp(
            serde_json::json!([n(1, "debut", serde_json::json!({ "signal": "boost" })), n(2, "repeter", serde_json::json!({ "n": 4, "s": 0.1 })),
                n(3, "ajouter", serde_json::json!({ "var": "k", "max": 3 })), n(4, "lire", serde_json::json!({ "var": "k" })),
                n(5, "compare", serde_json::json!({ "op": ">", "b": 2.5 })), n(6, "allumer", serde_json::json!({ "c": "#ff0000", "zones": ["pouce"] }))]),
            serde_json::json!([l(1, "go", 2, "go"), l(2, "tour", 3, "go"), l(4, "r", 5, "a"), l(5, "r", 6, "si")]),
        ));
        m.suivre(Some(Suivi { id: "a".into(), ..Default::default() }), t);
        let mut s = Signaux::default();
        s.etats.insert("boost");
        m.trame(Some(s), ms(t, 20));
        let mut allume = None;
        for k in 1..50 {
            let i = m.images(ms(t, k * 20)).0;
            if i[0][&0] == [255, 0, 0] && allume.is_none() {
                allume = Some(k * 20);
            }
        }
        assert!(allume.is_some_and(|a| (200..320).contains(&a)), "{allume:?}");
        assert_eq!(m.observation["vars"]["k"], 3.0, "la borne tient");
        assert_eq!(m.observation["v"]["2.i"], 4.0);
    }

    /// Un bouton ne fait pas la même chose selon qu'un effet joue ou non.
    #[test]
    fn bouton_pendant_un_effet() {
        let v = serde_json::json!({});
        let b = bp(
            serde_json::json!([
                n(1, "bouton", serde_json::json!({ "b": ["droite", 5] })),
                n(2, "encours", serde_json::json!({ "effet": "regle:Alerte", "s": 0.1 })),
                n(3, "branche", v),
                n(4, "ajouter", serde_json::json!({ "var": "pendant" })),
                n(5, "ajouter", serde_json::json!({ "var": "sinon" })),
            ]),
            serde_json::json!([l(1, "go", 3, "go"), l(2, "r", 3, "si"), l(3, "vrai", 4, "go"), l(3, "faux", 5, "go")]),
        );
        let (mut m, t) = moteur(b);
        let mut r = Config::defaut().regles.into_iter().find(|r| r.nom == "Missile en approche").unwrap();
        r.nom = "Alerte".into();
        m.cfg.regles = vec![r];
        m.suivre(Some(Suivi { id: "a".into(), ..Default::default() }), t);
        let appui = |m: &mut Moteur, x: u64, missile: bool| {
            let mut s = Signaux::default();
            if missile {
                s.etats.insert("alerte_missile");
            }
            m.trame(Some(s), ms(t, x));
            m.images(ms(t, x));
            m.images(ms(t, x + 10));
            m.bouton((Cote::Droite, 5), true, ms(t, x + 20));
            m.images(ms(t, x + 20));
            m.bouton((Cote::Droite, 5), false, ms(t, x + 30));
            m.images(ms(t, x + 30));
            let v = &m.observation["vars"];
            (v["pendant"].as_f64().unwrap_or(0.0), v["sinon"].as_f64().unwrap_or(0.0))
        };
        assert_eq!(appui(&mut m, 40, false), (0.0, 1.0));
        assert_eq!(appui(&mut m, 100, true), (1.0, 1.0));
        // L'alerte vient de finir : encore dans le délai, puis plus.
        assert_eq!(appui(&mut m, 150, false), (2.0, 1.0));
        assert_eq!(appui(&mut m, 400, false), (2.0, 2.0));
    }

    #[test]
    fn variable_au_curseur_ou_au_fil() {
        let j = |v| serde_json::json!(v);
        let (mut m, t) = moteur(bp(
            j(vec![n(1, "lire", serde_json::json!({ "var": "k", "v": 0.4 })), n(2, "debut", serde_json::json!({ "signal": "boost" })),
                n(3, "ajouter", serde_json::json!({ "var": "k" })), n(4, "calcul", serde_json::json!({ "b": 0.5 })), n(5, "lire", serde_json::json!({ "var": "s" }))]),
            j(vec![l(2, "go", 3, "go"), l(1, "r", 4, "a"), l(4, "r", 5, "v")]),
        ));
        m.suivre(Some(Suivi { id: "a".into(), ..Default::default() }), t);
        let v = |m: &mut Moteur, k| {
            m.images(ms(t, k));
            ["k", "s"].map(|x| (m.observation["vars"][x].as_f64().unwrap() * 100.0).round())
        };
        assert_eq!(v(&mut m, 20), [40.0, 90.0], "le curseur donne le départ, le fil est suivi");
        let mut s = Signaux::default();
        s.etats.insert("boost");
        m.trame(Some(s), ms(t, 40));
        assert_eq!(v(&mut m, 40)[0], 140.0, "une action change la variable");
        assert_eq!(v(&mut m, 60), [140.0, 190.0], "le curseur immobile ne la reprend pas");
        m.cfg.blueprints[0].noeuds[0].p.insert("v".into(), 0.2.into());
        assert_eq!(v(&mut m, 80), [20.0, 70.0], "le curseur bougé s'impose");
        // Une variable peut dépendre de sa propre valeur : elle avance d'une image à l'autre.
        bp(j(vec![n(1, "lire", serde_json::json!({})), n(2, "calcul", serde_json::json!({}))]), j(vec![l(1, "r", 2, "a"), l(2, "r", 1, "v")])).verifier(&anim_d_origine).unwrap();
    }

    #[test]
    fn boucle_sans_attente_coupee() {
        let (mut m, t) = moteur(bp(
            serde_json::json!([n(1, "lancement", serde_json::json!({})), n(2, "branche", serde_json::json!({}))]),
            serde_json::json!([l(1, "go", 2, "go"), l(2, "vrai", 2, "go")]),
        ));
        m.relancer("a");
        m.suivre(Some(Suivi { id: "a".into(), ..Default::default() }), t);
        m.images(ms(t, 20));
        assert_eq!(m.observation["trop"], true);
    }

    #[test]
    fn effet_led_par_led_en_phase() {
        let b = modeles().into_iter().find(|b| b.nom.contains("Radar")).unwrap();
        let (mut m, t) = moteur(b);
        let mut tetes = HashSet::new();
        for k in 0..100 {
            let i = m.images(ms(t, k * 20)).0;
            let somme = |l: &u8| i[0][l].iter().map(|v| *v as u32).sum::<u32>();
            tetes.insert(*ANNEAU.iter().max_by_key(|l| somme(l)).unwrap());
            assert_eq!(i[0], i[1], "les deux sticks tournent ensemble");
        }
        assert_eq!(tetes.len(), 8, "la lumière passe par toutes les LED de l'anneau");
    }

    #[test]
    fn test_en_continu_anime_chaque_modele() {
        for b in modeles() {
            let nom = b.nom.clone();
            let (mut m, t) = moteur(b);
            let s = || Some(Suivi { id: "modele".into(), seul: true, test: true, ..Default::default() });
            let (mut vu, mut tard) = (false, false);
            // Renouvelé chaque seconde comme le fait la page, sans repartir de zéro.
            for k in 0..500 {
                if k % 50 == 0 {
                    m.suivre(s(), ms(t, k * 20));
                }
                let e = eclaire(&m.images(ms(t, k * 20)).0);
                vu |= e;
                tard |= e && k > 400;
            }
            assert!(vu && tard, "{nom} doit s'allumer sans le jeu, et continuer");
        }
    }

    #[test]
    fn modification_visible_a_l_image_suivante() {
        let (mut m, t) = moteur(bp(serde_json::json!([n(1, "allumer", serde_json::json!({ "c": "#ff0000" }))]), serde_json::json!([])));
        assert_eq!(m.images(ms(t, 20)).0[0][&4], [255, 0, 0]);
        m.cfg.blueprints[0].noeuds[0].p.insert("c".into(), "#0000ff".into());
        assert_eq!(m.images(ms(t, 40)).0[0][&4], [0, 0, 255]);
    }

    #[test]
    fn priorite_et_essai_seul() {
        let mut b = bp(serde_json::json!([n(1, "allumer", serde_json::json!({ "c": "#0000ff" })), n(2, "etat", serde_json::json!({ "signal": "boost" }))]), serde_json::json!([l(2, "r", 1, "si")]));
        b.actif = false;
        let (mut m, t) = moteur(b);
        let s = |seul| Some(Suivi { id: "a".into(), seul, forces: HashMap::from([(2, 1.0)]), test: false });
        m.suivre(s(false), t);
        assert!(!eclaire(&m.images(ms(t, 20)).0), "coupé : rien sur les sticks");
        m.suivre(s(true), t);
        assert!(eclaire(&m.images(ms(t, 40)).0), "valeur forcée visible");
        assert!(!eclaire(&m.images(ms(t, 5000)).0), "l'essai s'arrête quand l'éditeur se ferme");
    }
}
