// Panneau d'état : joysticks reconnus, jeu lancé, jeu relié, et l'accès à l'éditeur.
const $ = (i) => document.getElementById(i);
const S = window.starled;
let vu = "", T = (s) => s, dernier = [null, { etat: "rien" }];

function ligne(classe, titre, detail, bouton) {
  const d = document.createElement("div"), i = document.createElement("i"), b = document.createElement("b"), s = document.createElement("small");
  d.className = "l " + classe;
  b.textContent = T(titre);
  s.textContent = s.title = T(detail);
  d.append(i, b);
  if (bouton) d.append(bouton);
  d.append(s);
  return d;
}

function bouton(texte, f, classe = "") {
  const b = document.createElement("button");
  b.textContent = T(texte);
  b.className = classe;
  b.onclick = f;
  return b;
}

function stick(nom, s, usine) {
  if (!s.branche) return ligne("", nom, "Pas branché");
  if (usine) return ligne("", nom, "Rendu à son éclairage d'usine", bouton("Reprendre", () => S.reprendre()));
  if (!s.erreur && s.alim) return ligne("at", nom, s.alim);
  if (!s.erreur) return ligne("ok", nom, "Reconnu, LED pilotées");
  return ligne("ko", nom, s.erreur, /autoriser/.test(s.erreur) ? bouton("Autoriser", () => S.autoriser()) : null);
}

function jeu(e) {
  if (!e.phrase) return ligne("ko", "Star Citizen", "Il manque la phrase secrète du jeu", bouton("Régler", () => S.editeur("Réglages")));
  if (e.relie) return ligne("ok", "Star Citizen", e.a_bord ? `Relié, à bord : ${e.vaisseau || "vaisseau"}` : "Lancé et relié");
  if (/refuse/.test(e.erreur)) return ligne("ko", "Star Citizen", "Le jeu refuse la phrase secrète", bouton("Régler", () => S.editeur("Réglages")));
  if (e.jeu) return ligne("at", "Star Citizen", "Lancé, liaison en attente");
  return ligne("", "Star Citizen", "Pas lancé, détecté dès qu'il démarre");
}

function dessiner(e) {
  dernier[0] = e;
  const t = JSON.stringify(e);
  if (t === vu) return;
  vu = t;
  if (!e) return $("m").replaceChildren(ligne("at", "Moteur des LED", "Démarrage…"));
  const l = [stick("Joystick gauche", e.sticks[0], e.usine), stick("Joystick droit", e.sticks[1], e.usine), jeu(e)];
  if (e.unique.actif && e.journal) l.push(ligne(e.unique.en_marche && !e.unique.interdits.length ? "ok" : "at", "Joystick unique (bêta)", e.unique.en_marche ? "En marche" : e.unique.erreur || "Démarrage…", bouton("Régler", () => S.editeur("Joysticks"))));
  else l.push(e.journal ? ligne("ok", "Dossier du jeu", "Trouvé") : ligne("ko", "Dossier du jeu", "Game.log introuvable", bouton("Régler", () => S.editeur("Réglages"))));
  if (e.test) l.push(Object.assign(document.createElement("p"), { className: "av", textContent: T("Un test est en cours, il masque le jeu.") }));
  else if (/enregistr/.test(e.erreur)) l.push(Object.assign(document.createElement("p"), { className: "av", textContent: T(e.erreur) }));
  l.push(bouton("Ouvrir l'éditeur", () => S.editeur(), "ed"));
  $("m").replaceChildren(...l);
}

/** Bandeau de mise à jour : proposée, en téléchargement, ou l'erreur et un nouvel essai. */
function bandeau(v) {
  dernier[1] = v;
  const t = {
    dispo: `Starled ${v.version} est disponible`,
    cherche: "Recherche d'une mise à jour…",
    "a-jour": "Starled est à jour",
    charge: `Téléchargement : ${v.part} %`,
    installe: "Installation, Starled va redémarrer…",
    erreur: v.erreur,
  }[v.etat];
  $("maj").hidden = !t;
  if (!t) return;
  const s = document.createElement("span");
  s.textContent = s.title = T(t);
  $("maj").style.setProperty("--n", v.etat === "charge" ? v.part : 0);
  const l = [s];
  if (v.etat === "dispo") l.push(bouton("Voir", () => S.maj("nouveautes")), bouton("Mettre à jour", () => S.maj(), "go"));
  if (v.etat === "erreur") l.push(bouton("Réessayer", () => S.maj()));
  $("maj").replaceChildren(...l);
}

/** Un plantage : ce qui s'est passé, et le journal pour comprendre. */
let panne = "";
function alerter(t) {
  panne = t;
  $("inc").hidden = !t;
  const s = document.createElement("span");
  s.textContent = T(t);
  $("inc").replaceChildren(s, bouton("Journal", () => S.journal()), bouton("×", () => S.incident("vu")));
}

$("x").onclick = () => S.cacher();
$("q").onclick = () => S.quitter();
$("dem").onchange = async (e) => {
  try {
    await S.demarrage(e.target.checked);
  } catch {
    e.target.checked = !e.target.checked;
  }
};
addEventListener("keydown", (e) => e.key === "Escape" && S.cacher());
/** Les textes de la page sont en français dans le HTML ; ils servent de clé, gardée de côté. */
function parler({ langue, dico }) {
  T = traducteur(dico);
  document.documentElement.lang = langue;
  $("q").textContent = T("Quitter");
  $("demt").textContent = T("Démarrer avec la session");
  $("x").ariaLabel = T("Fermer le panneau");
  $("x").title = T("Fermer, Starled reste dans la barre");
  vu = "";
  dessiner(dernier[0]);
  bandeau(dernier[1]);
  alerter(panne);
}
S.suivreLangue(parler);
S.suivre(dessiner);
S.suivreMaj(bandeau);
S.suivreIncident(alerter);
S.etat().then((x) => {
  dernier = [x.etat, x.maj];
  panne = x.panne;
  parler(x);
  $("v").textContent = x.version;
  $("auto").hidden = x.demarrage === null;
  $("dem").checked = !!x.demarrage;
});
