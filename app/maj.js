// Mises à jour depuis les versions publiées sur GitHub : cherchées toutes les six heures, proposées,
// et installées seulement quand le joueur le demande. Rien n'est envoyé, à part la demande de la page.
const { app, Notification, shell } = require("electron");
const { spawn } = require("node:child_process");
const { createHash } = require("node:crypto");
const { chmodSync, existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } = require("node:fs");
const { open } = require("node:fs/promises");
const { join } = require("node:path");
const { envSysteme, installee, sousService } = require("./installe");

const WIN = process.platform === "win32";
const DEPOT = "Artyrix/Starled";
// Pour les essais, un serveur de ce PC remplace GitHub.
const ESSAI = /^http:\/\/127\.0\.0\.1:\d+$/.test(process.env.STARLED_MAJ ?? "") ? process.env.STARLED_MAJ : "";
const DERNIERE = ESSAI ? `${ESSAI}/latest` : `https://api.github.com/repos/${DEPOT}/releases/latest`;
const FICHIERS = ESSAI ? `${ESSAI}/` : `https://github.com/${DEPOT}/releases/download/`;
const TAILLE_MAX = 600e6;

const nom = (v) => (WIN ? `Starled-Setup-${v}.exe` : `Starled-${v}-x86_64.AppImage`);

/** Trois nombres, rien d'autre : une préversion n'est jamais proposée. */
function lire(v) {
  const m = /^v?(\d{1,5})\.(\d{1,5})\.(\d{1,5})$/.exec(v ?? "");
  return m && m.slice(1).map(Number);
}

function plusRecente(a, b) {
  const x = lire(a), y = lire(b);
  if (!x || !y) return false;
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i];
  return false;
}

/** Ce qu'il faut prendre dans la réponse de GitHub, ou null si rien n'est à proposer. */
function choisir(r, actuelle) {
  const v = lire(r?.tag_name)?.join(".");
  if (!v || r.draft || r.prerelease || !plusRecente(v, actuelle)) return null;
  const f = (r.assets ?? []).find((x) => x.name === nom(v));
  const somme = /^sha256:([0-9a-f]{64})$/.exec(f?.digest ?? "")?.[1];
  if (!somme || !String(f.browser_download_url).startsWith(FICHIERS) || !(f.size > 0 && f.size < TAILLE_MAX)) return null;
  return { version: v, url: f.browser_download_url, taille: f.size, somme };
}

/** Télécharge à côté, vérifie la taille et l'empreinte, puis seulement donne son nom au fichier. */
async function telecharger({ version, url, taille, somme }, dossier, avance) {
  rmSync(dossier, { recursive: true, force: true });
  mkdirSync(dossier, { recursive: true });
  const but = join(dossier, nom(version)), part = `${but}.part`;
  const stop = new AbortController();
  let garde;
  const veiller = () => {
    clearTimeout(garde);
    garde = setTimeout(() => stop.abort(), 30000);
  };
  const f = await open(part, "wx", 0o600);
  try {
    veiller();
    const r = await fetch(url, { signal: stop.signal, headers: { "User-Agent": "Starled" } });
    if (!r.ok) throw new Error(`GitHub a répondu ${r.status}`);
    const h = createHash("sha256");
    let n = 0;
    for await (const b of r.body) {
      veiller();
      n += b.length;
      if (n > taille) throw new Error("Fichier trop gros");
      h.update(b);
      await f.writeFile(b);
      avance(n / taille);
    }
    if (n !== taille || h.digest("hex") !== somme) throw new Error("Fichier reçu abîmé");
    await f.sync();
  } catch (e) {
    await f.close();
    rmSync(part, { force: true });
    throw stop.signal.aborted ? new Error("La connexion s'est arrêtée") : e;
  } finally {
    clearTimeout(garde);
  }
  await f.close();
  renameSync(part, but);
  chmodSync(but, 0o755);
  return but;
}

const lancer = (cmd, args, options = {}) =>
  new Promise((ok, non) => {
    const p = spawn(cmd, args, { stdio: "ignore", env: envSysteme(), windowsHide: true, ...options });
    p.on("error", non);
    if (options.detached) p.on("spawn", () => (p.unref(), ok()));
    else p.on("exit", (c) => (c === 0 ? ok() : non(new Error(`code ${c}`))));
  });

/** L'installateur ferme cette copie, se met à sa place et la relance. */
async function installer(fichier) {
  if (WIN) {
    // Windows demande l'accord ; refusé, rien n'a changé et Starled tourne toujours.
    const args = [fichier, "/S", "--updated", "--force-run"];
    await lancer(join(process.resourcesPath, "elevate.exe"), args).catch(() => {
      throw new Error("Windows n'a pas eu ton accord");
    });
  } else if (await sousService()) {
    // Hors du service : l'arrêter emporterait aussi l'installateur.
    await lancer("systemd-run", ["--user", "--collect", "--quiet", fichier, "--session"]);
  } else await lancer(fichier, ["--session"], { detached: true });
}

/* ---------- Suivi ---------- */
const DOSSIER = () => join(app.getPath("userData"), "mise-a-jour");
const MEMOIRE = () => join(app.getPath("userData"), "mise-a-jour.json");

let offre = null, prevenir = () => {}, montrer = () => {}, notif = null, enCours = false;
let vue = { etat: "rien", version: "", part: 0, erreur: "" };
let memoire = { chercher: true, annoncee: "", version: "" };

function changer(x) {
  vue = { ...vue, ...x };
  prevenir(vue);
}

function retenir(x) {
  memoire = { ...memoire, ...x };
  try {
    mkdirSync(app.getPath("userData"), { recursive: true });
    writeFileSync(MEMOIRE(), JSON.stringify(memoire));
  } catch (e) {
    console.error("Mise à jour :", e.message);
  }
}

let T = (s) => s;

function notifier(titre, body) {
  if (!Notification.isSupported()) return;
  notif = new Notification({ title: T(titre), body: T(body), icon: join(__dirname, "images", "icone.png"), silent: true });
  notif.on("click", () => montrer());
  notif.show();
}

/** « À la main » : la réponse est montrée même s'il n'y a rien. */
async function chercher(main = false) {
  if (enCours || !["rien", "a-jour", "erreur", "dispo"].includes(vue.etat)) return;
  enCours = true;
  if (main) changer({ etat: "cherche", erreur: "" });
  try {
    const r = await fetch(DERNIERE, { signal: AbortSignal.timeout(15000), headers: { "User-Agent": "Starled", Accept: "application/vnd.github+json" } });
    // 404 : aucune version publiée.
    if (!r.ok && r.status !== 404) throw new Error(`GitHub a répondu ${r.status}`);
    offre = r.ok ? choisir(await r.json(), app.getVersion()) : null;
    changer(offre ? { etat: "dispo", version: offre.version, erreur: "" } : { etat: main ? "a-jour" : "rien", erreur: "" });
    if (vue.etat === "a-jour") setTimeout(() => vue.etat === "a-jour" && changer({ etat: "rien" }), 6000);
  } catch (e) {
    console.error("Mise à jour :", e.message);
    if (main) changer({ etat: "erreur", erreur: "GitHub ne répond pas" });
  } finally {
    enCours = false;
  }
}

async function mettreAJour() {
  if (enCours || !["dispo", "erreur"].includes(vue.etat)) return;
  if (!offre) return chercher(true);
  enCours = true;
  try {
    changer({ etat: "charge", part: 0, erreur: "" });
    const f = await telecharger(offre, DOSSIER(), (p) => {
      const n = Math.floor(p * 100);
      if (n !== vue.part) changer({ part: n });
    });
    changer({ etat: "installe" });
    await installer(f);
    // Cette copie est fermée par l'installateur ; toujours là, c'est qu'il a échoué.
    setTimeout(() => changer({ etat: "erreur", erreur: "L'installation n'a pas abouti" }), 120000);
  } catch (e) {
    console.error("Mise à jour :", e.message);
    changer({ etat: "erreur", erreur: e.code === "ENOSPC" ? "Plus de place sur le disque" : e.message });
  } finally {
    enCours = false;
  }
}

/** Jamais d'annonce pendant une partie : elle attend que le jeu soit fermé. */
function annoncer(enJeu) {
  if (enJeu || vue.etat !== "dispo" || memoire.annoncee === vue.version) return;
  retenir({ annoncee: vue.version });
  notifier(`Starled ${vue.version} est disponible`, "Clique pour voir le panneau et faire la mise à jour.");
}

/** Sous Windows, l'installateur qui vient de nous relancer peut encore tenir son fichier. */
function nettoyer() {
  if (vue.etat === "charge" || vue.etat === "installe") return;
  try {
    rmSync(DOSSIER(), { recursive: true, force: true });
  } catch {}
}

function demarrer(surChange, ouvrir) {
  prevenir = surChange;
  montrer = ouvrir;
  try {
    memoire = { ...memoire, ...JSON.parse(readFileSync(MEMOIRE(), "utf8")) };
  } catch {}
  nettoyer();
  setTimeout(nettoyer, 60000);
  const v = app.getVersion();
  // Un peu plus tard : le moteur a donné la langue.
  if (memoire.version && plusRecente(v, memoire.version)) setTimeout(() => notifier(`Starled ${v} est installé`, "La mise à jour est terminée."), 4000);
  if (memoire.version !== v) retenir({ version: v });
  if (!possible()) return;
  const passage = () => memoire.chercher && void chercher();
  setTimeout(passage, 8000);
  setInterval(passage, 6 * 3600e3);
}

/** Une copie lancée depuis les sources, ou sans être installée, ne se remplace pas. */
const possible = () => app.isPackaged && (WIN ? existsSync(join(process.resourcesPath, "elevate.exe")) : installee());

module.exports = {
  demarrer, chercher, mettreAJour, annoncer, possible, plusRecente, choisir, telecharger,
  vue: () => vue,
  traduire: (f) => (T = f),
  automatique: () => memoire.chercher,
  reglerAutomatique: (oui) => retenir({ chercher: oui }),
  nouveautes: () => shell.openExternal(`https://github.com/${DEPOT}/releases/latest`),
};
