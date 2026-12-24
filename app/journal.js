// Le journal : un fichier sur ce PC, jamais envoyé. Il garde les démarrages, les messages du moteur
// et les erreurs, pour comprendre un plantage après coup.
const { appendFileSync, mkdirSync, readFileSync, renameSync, statSync } = require("node:fs");
const { homedir, userInfo } = require("node:os");
const { join } = require("node:path");

const MAX = 1 << 20; // 1 Mo, plus l'ancien fichier

let fichier = "", taille = 0, repete = ["", 0], minute = [0, 0];

/** Le nom de la session n'a rien à faire dans un rapport qu'on colle sur Discord. */
function anonyme(t) {
  let nom = "";
  try {
    nom = userInfo().username;
  } catch {}
  t = t.replaceAll(homedir(), "~");
  return nom ? t.replaceAll(`/${nom}/`, "/~/").replaceAll(`\\${nom}\\`, "\\~\\") : t;
}

function ajouter(l) {
  const t = `${l}\n`;
  try {
    if (taille > MAX) {
      renameSync(fichier, fichier.replace(/\.log$/, ".ancien.log"));
      taille = 0;
    }
    appendFileSync(fichier, t);
    taille += Buffer.byteLength(t);
  } catch {} // Disque plein : le journal ne doit rien casser.
}

function ecrire(source, texte) {
  if (!fichier) return;
  texte = anonyme(String(texte).trimEnd()).slice(0, 4000);
  const cle = source + texte;
  if (cle === repete[0]) return void repete[1]++;
  const d = new Date(), h = new Date(d - d.getTimezoneOffset() * 60000).toISOString().slice(0, 23).replace("T", " ");
  if (repete[1]) ajouter(`${h} [${source}] (ligne précédente répétée ${repete[1]} fois)`);
  repete = [cle, 0];
  // Une erreur en boucle ne remplit pas le disque.
  const m = Math.floor(d / 60000);
  if (minute[0] !== m) minute = [m, 0];
  if (++minute[1] > 300) return;
  ajouter(`${h} [${source}] ${texte}`);
}

function ouvrir(dossier) {
  mkdirSync(dossier, { recursive: true });
  fichier = join(dossier, "starled.log");
  repete = ["", 0];
  try {
    taille = statSync(fichier).size;
  } catch {
    taille = 0;
  }
}

function derniers(n) {
  try {
    return readFileSync(fichier, "utf8").trimEnd().split("\n").slice(-n).join("\n");
  } catch {
    return "";
  }
}

module.exports = { ouvrir, ecrire, derniers, anonyme, chemin: () => fichier };
