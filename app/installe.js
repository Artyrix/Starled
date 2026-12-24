// L'AppImage, ouverte de n'importe où, se copie à sa place, s'ajoute au menu et démarre avec la
// session. Rien hors du dossier personnel, aucun droit d'administrateur. Une AppImage plus récente
// met à jour. Même principe que GhostNet Relais.
const { app } = require("electron");
const { execFile, execFileSync, spawn } = require("node:child_process");
const { chmodSync, copyFileSync, existsSync, mkdirSync, realpathSync, renameSync, rmSync, writeFileSync } = require("node:fs");
const { homedir } = require("node:os");
const { dirname, join } = require("node:path");

const DONNEES = process.env.XDG_DATA_HOME || join(homedir(), ".local", "share");
const CONFIG = process.env.XDG_CONFIG_HOME || join(homedir(), ".config");
const DOSSIER = join(DONNEES, "starled");
const BIN = join(DOSSIER, "Starled.AppImage");
const ICONE = join(DONNEES, "icons", "hicolor", "512x512", "apps", "starled.png");
const MENU = join(DONNEES, "applications", "starled.desktop");
const SERVICE = "starled.service";
const UNITE = join(CONFIG, "systemd", "user", SERVICE);
const AUTO = join(CONFIG, "autostart", "starled.desktop");

/** Laissé à la copie qui démarre : ouverte à la main, elle montre son panneau. */
const drapeau = () => join(app.getPath("userData"), "montrer");

/** Sans les bibliothèques que l'AppImage apporte avec elle. */
function envSysteme() {
  const e = { ...process.env };
  for (const k of ["APPIMAGE", "APPDIR", "ARGV0", "LD_LIBRARY_PATH"]) delete e[k];
  return e;
}

const systemctl = (...a) =>
  new Promise((r) => execFile("systemctl", ["--user", ...a], { env: envSysteme(), timeout: 15000 }, (err, out) => r(err ? null : out.trim())));

const bureau = (args = "") => `[Desktop Entry]
Type=Application
Name=Starled
Comment=Joystick LEDs follow your ship in Star Citizen
Comment[fr]=Les LED des joysticks suivent le vaisseau dans Star Citizen
Comment[de]=Die Joystick-LEDs folgen deinem Schiff in Star Citizen
Comment[es]=Los LED de los joysticks siguen a tu nave en Star Citizen
Exec="${BIN}"${args}
Icon=starled
Terminal=false
Categories=Game;
StartupWMClass=starled
`;

const unite = `[Unit]
Description=Starled
PartOf=graphical-session.target
After=graphical-session.target plasma-plasmashell.service

[Service]
ExecStart="${BIN}" --session
Restart=on-failure
RestartSec=5
TimeoutStopSec=10
KillMode=mixed

[Install]
WantedBy=graphical-session.target
`;

function ecrire(f, t) {
  mkdirSync(dirname(f), { recursive: true });
  writeFileSync(f, t);
}

function installee() {
  try {
    return !!process.env.APPIMAGE && realpathSync(process.env.APPIMAGE) === realpathSync(BIN);
  } catch {
    return false;
  }
}

/** Cette copie est-elle tenue par le service de la session ? */
const sousService = async () => existsSync(UNITE) && (await systemctl("show", "-p", "MainPID", "--value", SERVICE)) === String(process.pid);

/** Windows : le registre de l'utilisateur ; activé à la première ouverture après l'installation. */
const WIN = process.platform === "win32";
const ENTREE = { name: "Starled", args: ["--session"] };

/** Démarre avec la session ? null : copie non installée, la question ne se pose pas. */
async function auDemarrage() {
  if (WIN) return app.isPackaged ? app.getLoginItemSettings(ENTREE).openAtLogin : null;
  if (!installee()) return null;
  return existsSync(UNITE) ? (await systemctl("is-enabled", SERVICE)) === "enabled" : existsSync(AUTO);
}

async function reglerDemarrage(oui) {
  if (WIN) return app.setLoginItemSettings({ ...ENTREE, openAtLogin: oui });
  if (existsSync(UNITE)) {
    if ((await systemctl(oui ? "enable" : "disable", SERVICE)) === null) throw new Error("Le système a refusé le changement.");
  } else if (oui) ecrire(AUTO, bureau(" --session"));
  else rmSync(AUTO, { force: true });
}

/** Arrête la copie en marche, s'il y en a une, et l'attend. */
async function finirAutre() {
  await systemctl("stop", SERVICE);
  for (let i = 0; i < 40; i++) {
    if (app.requestSingleInstanceLock({ quitter: true })) break;
    await new Promise((r) => setTimeout(r, 250));
  }
  app.releaseSingleInstanceLock();
}

async function installer(de) {
  const connue = existsSync(BIN);
  mkdirSync(DOSSIER, { recursive: true });
  // Copiée à côté puis déplacée : jamais un programme à moitié écrit à sa place.
  copyFileSync(de, `${BIN}.neuf`);
  chmodSync(`${BIN}.neuf`, 0o755);
  await finirAutre();
  renameSync(`${BIN}.neuf`, BIN);
  mkdirSync(dirname(ICONE), { recursive: true });
  copyFileSync(join(__dirname, "images", "icone.png"), ICONE);
  ecrire(MENU, bureau());
  if (!connue) {
    // Raccourci sur le bureau, à la première installation seulement : retiré, il ne revient pas.
    try {
      const d = execFileSync("xdg-user-dir", ["DESKTOP"], { env: envSysteme(), encoding: "utf8" }).trim();
      if (d && d !== homedir()) {
        ecrire(join(d, "starled.desktop"), bureau());
        chmodSync(join(d, "starled.desktop"), 0o755);
      }
    } catch {}
  }
  if ((await systemctl("is-active", "graphical-session.target")) === "active") {
    ecrire(UNITE, unite);
    rmSync(AUTO, { force: true });
    await systemctl("daemon-reload");
    // Une mise à jour garde le choix de l'utilisateur.
    if (!connue) await systemctl("enable", SERVICE);
  } else if (!connue) ecrire(AUTO, bureau(" --session"));
}

async function lancerInstallee() {
  mkdirSync(app.getPath("userData"), { recursive: true });
  // « --session » : installation discrète, sans ouvrir le panneau.
  if (!process.argv.includes("--session")) writeFileSync(drapeau(), "");
  if (existsSync(UNITE) && (await systemctl("start", SERVICE)) !== null) return;
  spawn(BIN, ["--session"], { detached: true, stdio: "ignore", env: envSysteme() }).unref();
}

/** Les réglages de l'utilisateur, dans ~/.config/starled, ne sont pas touchés. */
async function desinstaller() {
  await systemctl("disable", SERVICE);
  await finirAutre();
  let d = "";
  try {
    d = execFileSync("xdg-user-dir", ["DESKTOP"], { env: envSysteme(), encoding: "utf8" }).trim();
  } catch {}
  for (const f of [UNITE, AUTO, MENU, ICONE, BIN, ...(d ? [join(d, "starled.desktop")] : [])]) rmSync(f, { force: true });
  await systemctl("daemon-reload");
}

/** Vrai quand le travail de cette copie s'arrête là. Avec son propre profil, elle n'installe rien. */
async function preparer() {
  if (WIN && app.isPackaged && !process.env.STARLED_PROFIL) {
    const f = join(app.getPath("userData"), "installee");
    if (!existsSync(f)) {
      ecrire(f, "");
      await reglerDemarrage(true);
    }
    return false;
  }
  const de = process.env.APPIMAGE;
  if (!de || process.env.STARLED_PROFIL || process.argv.includes("--sans-installer")) return false;
  if (process.argv.includes("--desinstaller")) {
    await desinstaller();
    return true;
  }
  if (!installee()) {
    try {
      await installer(de);
    } catch (e) {
      console.error("Installation impossible :", e.message);
      return false; // elle marche quand même, d'où elle est
    }
    await lancerInstallee();
    return true;
  }
  // Ouverte depuis le menu alors que rien ne tourne : le service la prend en charge.
  if (!process.argv.includes("--session") && existsSync(UNITE) && (await systemctl("is-active", SERVICE)) !== "active") {
    await lancerInstallee();
    return true;
  }
  return false;
}

function panneauDemande() {
  const oui = existsSync(drapeau()) || !process.argv.includes("--session");
  rmSync(drapeau(), { force: true });
  return oui;
}

module.exports = { preparer, panneauDemande, auDemarrage, reglerDemarrage, envSysteme, installee, sousService };
