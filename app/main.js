// L'application du bureau : icône dans la barre, petit panneau d'état, fenêtre d'édition.
// Tout le travail (jeu, joysticks, effets) est fait par le moteur Rust, lancé ici.
const { app, BrowserWindow, ipcMain, Menu, nativeImage, screen, session, Tray } = require("electron");
const { execFile, spawn } = require("node:child_process");
const { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const { createInterface } = require("node:readline");
const { preparer, panneauDemande, auDemarrage, reglerDemarrage, envSysteme } = require("./installe");
const maj = require("./maj");
const { traducteur, choisirLangue } = require("./langue");

if (process.env.STARLED_PROFIL) app.setPath("userData", process.env.STARLED_PROFIL);
else app.setPath("userData", join(app.getPath("appData"), "starled", "application"));

const WIN = process.platform === "win32";
if (WIN) app.setAppUserModelId("io.github.artyrix.starled");

const IMAGES = join(__dirname, "images");
const TITRE = "Starled : état";
const TAILLE = { width: 360, height: 496 };
const MOTEUR = app.isPackaged ? join(process.resourcesPath, `starled-moteur${WIN ? ".exe" : ""}`) : join(__dirname, "..", "target", "release", "starled");
const webPreferences = { preload: join(__dirname, "preload.js"), contextIsolation: true, sandbox: true, nodeIntegration: false };

let tray = null, panneau = null, editeur = null, moteur = null;
let port = 0, etat = null, quitte = false, cacheA = 0, image = "";

/* ---------- Langue ---------- */
let langue = "fr", dico = null, T = (s) => s;
/** Celle des réglages, donnée par le moteur ; « auto » suit le système. */
function reglerLangue(reglage) {
  const l = choisirLangue(reglage, app.getPreferredSystemLanguages());
  if (l === langue) return;
  langue = l;
  dico = l === "fr" ? null : JSON.parse(readFileSync(join(__dirname, "langues", `${l}.json`), "utf8"));
  T = traducteur(dico);
  maj.traduire(T);
  image = "";
  if (panneau && !panneau.isDestroyed()) panneau.webContents.send("langue", { langue, dico });
}

/* ---------- Moteur ---------- */
function lancerMoteur() {
  const m = spawn(MOTEUR, ["moteur"], { env: envSysteme(), stdio: ["pipe", "pipe", "inherit"], windowsHide: true });
  moteur = m;
  const debut = Date.now();
  createInterface({ input: m.stdout }).on("line", (l) => {
    console.log(l);
    const p = /^Réglages : http:\/\/127\.0\.0\.1:(\d+)/.exec(l);
    if (!p) return;
    const change = port && port !== +p[1];
    port = +p[1];
    if (change && editeur) void editeur.loadURL(adresse());
    void regarder();
  });
  let fini = false;
  const fin = (e) => {
    if (fini) return;
    fini = true;
    if (e instanceof Error) console.error("Moteur :", e.message);
    if (moteur === m) moteur = null;
    etat = null;
    montrerEtat();
    // Relancé tout seul ; moins vite s'il ne tient pas.
    if (!quitte) setTimeout(lancerMoteur, Date.now() - debut > 10000 ? 500 : 4000);
  };
  m.on("error", fin);
  m.on("exit", fin);
}

const adresse = (vue = "") => `http://127.0.0.1:${port}/${vue ? "#" + encodeURIComponent(vue) : ""}`;

async function regarder() {
  if (!port || !moteur) return;
  try {
    const r = await fetch(adresse() + "etat", { signal: AbortSignal.timeout(1500) });
    etat = await r.json();
    reglerLangue(etat.langue);
  } catch {
    etat = null;
  }
  montrerEtat();
  maj.annoncer(!!etat?.jeu);
}

/* ---------- Mise à jour ---------- */
let etatMaj = "";
function montrerMaj(v) {
  for (const w of [panneau, editeur]) if (w && !w.isDestroyed()) w.webContents.send("maj", v);
  if (v.etat !== etatMaj) image = "";
  etatMaj = v.etat;
  montrerEtat();
}

/** Les lignes du menu de l'icône. */
function menuMaj() {
  if (!maj.possible()) return [];
  const v = maj.vue();
  const ligne = {
    dispo: { label: T(`Installer Starled ${v.version}`), click: () => (montrerPanneau(), maj.mettreAJour()) },
    charge: { label: T("Téléchargement…"), enabled: false },
    installe: { label: T("Installation…"), enabled: false },
  }[v.etat] ?? { label: T("Chercher une mise à jour"), click: () => (montrerPanneau(), maj.chercher(true)) };
  return [
    { type: "separator" },
    ligne,
    { label: T("Chercher toute seule"), type: "checkbox", checked: maj.automatique(), click: (m) => maj.reglerAutomatique(m.checked) },
  ];
}

/* ---------- Barre des tâches ---------- */
function resume() {
  if (!etat) return ["off", "Démarrage…"];
  const n = etat.sticks.filter((s) => s.branche && !s.erreur).length;
  const j = n === 2 ? "2 joysticks" : n === 1 ? "1 joystick" : "aucun joystick";
  if (etat.relie) return [n ? "relie" : "off", `Relié à Star Citizen, ${j}`];
  return [n ? "attente" : "off", `${etat.jeu ? "Star Citizen lancé, pas encore relié" : "En attente de Star Citizen"}, ${j}`];
}

function montrerEtat() {
  if (panneau && !panneau.isDestroyed()) panneau.webContents.send("etat", etat);
  if (!tray) return;
  const [i, t] = resume();
  if (image !== i + t) {
    image = i + t;
    tray.setImage(nativeImage.createFromPath(join(IMAGES, `${i}.png`)));
    tray.setToolTip(T(`Starled : ${t}`));
    tray.setContextMenu(
      Menu.buildFromTemplate([
        { label: T(t), enabled: false },
        { type: "separator" },
        { label: T("Voir l'état"), click: () => montrerPanneau() },
        { label: T("Ouvrir l'éditeur"), click: () => ouvrirEditeur() },
        ...menuMaj(),
        { type: "separator" },
        { label: T("Quitter Starled"), click: () => app.quit() },
      ]),
    );
  }
}

function creerTray() {
  tray?.destroy();
  tray = new Tray(nativeImage.createFromPath(join(IMAGES, "off.png")));
  tray.on("click", () => basculerPanneau());
  image = "";
  montrerEtat();
}

const busctl = (...a) => new Promise((ok, non) => execFile("busctl", ["--user", ...a], { env: envSysteme(), timeout: 3000 }, (e, out) => (e ? non(e) : ok(out))));

/** À l'ouverture de session, la barre peut arriver après nous : une icône posée avant resterait invisible. */
async function attendreBarre() {
  for (let i = 0; i < 30; i++) {
    const r = await busctl("call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameHasOwner", "s", "org.kde.StatusNotifierWatcher").catch(() => "true");
    if (/true/.test(r)) return;
    await new Promise((r) => setTimeout(r, 1000));
  }
}

/** Le bureau peut perdre l'icône (vu avec GhostNet Relais) : on la refait. */
async function garderTray() {
  const l = await busctl("get-property", "org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher", "org.kde.StatusNotifierWatcher", "RegisteredStatusNotifierItems").catch(() => null);
  if (l !== null && !l.includes(`StatusNotifierItem-${process.pid}-`)) creerTray();
}

/* ---------- Panneau d'état ---------- */
/**
 * Sous Wayland, une application ne place pas ses fenêtres, mais KWin le peut : un petit script
 * range le panneau dans le coin de l'écran où se trouve la souris, au-dessus de la barre.
 */
const KDE = process.env.XDG_SESSION_TYPE === "wayland" && /KDE/i.test(process.env.XDG_CURRENT_DESKTOP ?? "");
const SCRIPT = "starled-panneau";

async function chargerKwin() {
  const f = join(tmpdir(), `${SCRIPT}-${process.pid}.js`);
  writeFileSync(f, `function place(w) {
  if (!w || w.pid !== ${process.pid} || w.caption !== ${JSON.stringify(TITRE)}) return;
  const a = workspace.clientArea(KWin.PlacementArea, workspace.screenAt(workspace.cursorPos), workspace.currentDesktop);
  w.frameGeometry = { x: a.x + a.width - ${TAILLE.width + 12}, y: a.y + a.height - ${TAILLE.height + 12}, width: ${TAILLE.width}, height: ${TAILLE.height} };
  w.keepAbove = true;
  workspace.activeWindow = w;
}
workspace.windowAdded.connect(place);
for (const w of workspace.windowList()) place(w);
`);
  try {
    await busctl("call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "unloadScript", "s", SCRIPT).catch(() => "");
    const id = (await busctl("call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "loadScript", "ss", f, SCRIPT)).trim().split(/\s+/)[1];
    await busctl("call", "org.kde.KWin", `/Scripting/Script${id}`, "org.kde.kwin.Script", "run");
  } catch {
    // Sans ce script, le panneau s'ouvre où KWin le met.
  } finally {
    rmSync(f, { force: true });
  }
}

function creerPanneau() {
  panneau = new BrowserWindow({
    ...TAILLE, title: TITRE, frame: false, resizable: false, movable: false, minimizable: false, maximizable: false,
    fullscreenable: false, skipTaskbar: true, alwaysOnTop: true, show: false, backgroundColor: "#0b1218", icon: join(IMAGES, "icone.png"), webPreferences,
  });
  garder(panneau);
  panneau.on("page-title-updated", (e) => e.preventDefault());
  panneau.on("blur", () => {
    cacheA = Date.now();
    cacher();
  });
  panneau.on("close", (e) => {
    if (quitte) return;
    e.preventDefault();
    cacher();
  });
  void panneau.loadFile(join(__dirname, "popup.html"));
}

function cacher() {
  if (panneau?.isVisible()) panneau.hide();
}

function basculerPanneau() {
  if (panneau.isVisible()) return cacher();
  // Caché à l'instant par ce même clic : il voulait dire « fermer ».
  if (Date.now() - cacheA > 250) montrerPanneau();
}

function montrerPanneau() {
  if (process.env.XDG_SESSION_TYPE !== "wayland") {
    const b = tray?.getBounds(), p = b?.width ? { x: b.x + b.width / 2, y: b.y } : screen.getCursorScreenPoint();
    const a = screen.getDisplayNearestPoint(p).workArea;
    panneau.setBounds({ x: a.x + a.width - TAILLE.width - 12, y: p.y < a.y + a.height / 2 ? a.y + 12 : a.y + a.height - TAILLE.height - 12, ...TAILLE });
  }
  panneau.show();
  panneau.focus();
}

/* ---------- Fenêtre d'édition ---------- */
const FENETRE = () => join(app.getPath("userData"), "fenetre.json");

function garder(w) {
  w.setMenu(null);
  w.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  w.webContents.on("will-navigate", (e, u) => {
    if (!port || !u.startsWith(adresse())) e.preventDefault();
  });
}

function ouvrirEditeur(vue) {
  cacher();
  if (!port) return;
  if (editeur) {
    if (editeur.isMinimized()) editeur.restore();
    editeur.show();
    editeur.focus();
    if (vue) void editeur.webContents.executeJavaScript(`aller(${JSON.stringify(vue)})`).catch(() => {});
    return;
  }
  let b = {};
  try {
    b = JSON.parse(readFileSync(FENETRE(), "utf8"));
  } catch {}
  const w = new BrowserWindow({
    width: Math.max(1100, b.width || 1500), height: Math.max(660, b.height || 900), minWidth: 1100, minHeight: 660,
    title: "Starled", frame: false, backgroundColor: "#060a0e", icon: join(IMAGES, "icone.png"), webPreferences,
  });
  editeur = w;
  garder(w);
  if (b.agrandie) w.maximize();
  // Fermer libère la mémoire ; les effets continuent, ils vivent dans le moteur.
  w.on("close", () => {
    mkdirSync(app.getPath("userData"), { recursive: true });
    const n = w.getNormalBounds();
    writeFileSync(FENETRE(), JSON.stringify({ width: n.width, height: n.height, agrandie: w.isMaximized() }));
  });
  w.on("closed", () => (editeur = null));
  void w.loadURL(adresse(vue)).catch((e) => console.error("Éditeur :", e.message));
}

/* ---------- Appels des pages ---------- */
function appels() {
  ipcMain.handle("fenetre", (e, quoi) => {
    const w = BrowserWindow.fromWebContents(e.sender);
    if (quoi === "reduire") w.minimize();
    else if (quoi === "agrandir") w.isMaximized() ? w.unmaximize() : w.maximize();
    else if (quoi === "fermer") w.close();
  });
  ipcMain.handle("etat", async () => ({ etat, demarrage: await auDemarrage(), version: app.getVersion(), maj: maj.vue(), langue, dico }));
  ipcMain.handle("maj", (_e, quoi) => (quoi === "nouveautes" ? void maj.nouveautes() : void maj.mettreAJour()));
  ipcMain.handle("editeur", (_e, vue) => ouvrirEditeur(["Effets", "Blueprints", "Animations", "Constructeurs", "Test", "Joysticks", "Réglages"].includes(vue) ? vue : ""));
  ipcMain.handle("demarrage", (_e, oui) => reglerDemarrage(!!oui));
  ipcMain.handle("cacher", () => cacher());
  ipcMain.handle("quitter", () => app.quit());
  // Le moteur s'en charge ; le système demande l'accord du joueur.
  ipcMain.handle("autoriser", async () => (await fetch(adresse() + "autoriser", { method: "POST", headers: { "X-Starled": "1" } })).ok);
  ipcMain.handle("reprendre", async () => (await fetch(adresse() + "usine", { method: "PUT", headers: { "X-Starled": "1" }, body: "non" })).ok);
}

/* ---------- Démarrage ---------- */
app.on("before-quit", () => {
  if (!quitte && KDE) execFile("busctl", ["--user", "call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "unloadScript", "s", SCRIPT], { env: envSysteme(), timeout: 2000 }, () => {});
  quitte = true;
  // Fin de l'entrée standard : le moteur remet les LED au repos, enregistre et s'arrête.
  moteur?.stdin.end();
});
app.on("window-all-closed", () => {});

function demarrer() {
  app.on("second-instance", (_e, _a, _d, x) => (x?.quitter ? app.quit() : montrerPanneau()));
  void app.whenReady().then(async () => {
    appels();
    reglerLangue("auto"); // en attendant le moteur
    // Les pages ne parlent qu'au moteur.
    session.defaultSession.webRequest.onBeforeRequest((d, ok) => ok({ cancel: !(/^(file|data|devtools|blob):/.test(d.url) || (port && d.url.startsWith(adresse()))) }));
    session.defaultSession.setPermissionRequestHandler((_w, _p, ok) => ok(false));
    lancerMoteur();
    setInterval(() => void regarder(), 1000);
    if (KDE) await chargerKwin();
    creerPanneau();
    if (!WIN) await attendreBarre();
    creerTray();
    if (!WIN) setInterval(() => void garderTray(), 20000);
    maj.demarrer(montrerMaj, montrerPanneau);
    if (panneauDemande()) {
      if (panneau.webContents.isLoading()) panneau.webContents.once("did-finish-load", montrerPanneau);
      else montrerPanneau();
    }
  });
}

void preparer().then((fini) => {
  if (fini || !app.requestSingleInstanceLock()) return app.exit();
  if (!existsSync(MOTEUR)) console.error("Moteur introuvable :", MOTEUR);
  demarrer();
});
