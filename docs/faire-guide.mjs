// Écrit docs/guide*.md à partir du guide de l'application (src/page/guide.js) et de la liste des blocs.
// Après une compilation : node docs/faire-guide.mjs
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
const require = createRequire(import.meta.url), ici = import.meta.dirname, R = join(ici, "..");
const { GUIDE, EXEMPLES } = require("../src/page/guide.js"), { LANGUES, traducteur } = require("../app/langue.js");

// Le moteur connaît les blocs ; lancé à part, sans toucher aux réglages ni aux joysticks.
const d = mkdtempSync(join(tmpdir(), "starled-guide-")), PORT = "18599";
const m = spawn(join(R, "target/release/starled"), ["moteur"], { stdio: ["pipe", "ignore", "ignore"], env: { ...process.env, XDG_CONFIG_HOME: d, STARLED_CONFIG: join(d, "effets.json"), STARLED_PHRASE_FICHIER: join(d, "phrase"), STARLED_PORT: PORT, STARLED_ADRESSE: "127.0.0.1:9", STARLED_SANS_LED: "1" } });
let C;
for (let i = 0; !C && i < 50; i++) {
  await new Promise((r) => setTimeout(r, 100));
  C = await fetch(`http://127.0.0.1:${PORT}/catalogue`).then((r) => r.json()).catch(() => null);
}
m.kill();
rmSync(d, { recursive: true, force: true });
if (!C) throw new Error("le moteur ne répond pas");

const fichier = (l) => (l === "en" ? "guide.md" : `guide.${l}.md`);
const TYPES = { x: "Action", b: "Oui ou non", n: "Un nombre", c: "Une couleur" };
for (const l of Object.keys(LANGUES)) {
  const T = traducteur(l === "fr" ? null : JSON.parse(readFileSync(join(R, "app/langues", `${l}.json`), "utf8")));
  const liste = (p) => p.map((x) => `${x[1] ? T(x[1]) : ""}${x[1] ? " (" : ""}${x[1] ? T(TYPES[x[2]]).toLowerCase() : T(TYPES[x[2]])}${x[1] ? ")" : ""}`).join(", ") || "–";
  const bloc = (g) => `### ${T(g.nom)}\n\n${T(g.aide)}\n\n${EXEMPLES[g.id] ? `*${T(`Exemple : ${EXEMPLES[g.id]}`)}*\n\n` : ""}` +
    (g.id === "note" ? "" : `- **${T("Entrées")}** : ${liste(g.entrees)}\n- **${T("Sorties")}** : ${liste(g.sorties)}\n\n`).replaceAll(" : ", l === "fr" ? " : " : ": ");
  let t = `<!-- docs/faire-guide.mjs -->\n# Starled : ${T("Guide")}\n\n${Object.entries(LANGUES).map(([c, n]) => (c === l ? `**${n}**` : `[${n}](${fichier(c)})`)).join(" · ")}\n\n`;
  if (l !== "fr") t = t.replace("# Starled : ", "# Starled: ");
  for (const [id, titre, corps] of GUIDE) {
    t += `## ${T(titre)}\n\n`;
    if (id === "effet") t += `![](captures/guide-effect-${l === "fr" ? "fr" : "en"}.jpg)\n\n`;
    if (id === "blueprint") t += `![](captures/guide-blueprint-${l === "fr" ? "fr" : "en"}.jpg)\n\n`;
    for (const [sorte, x] of corps) {
      if (sorte === "p") t += `${T(x)}\n\n`;
      if (sorte === "etapes") t += x.map((e, i) => `${i + 1}. ${T(e)}\n`).join("") + "\n";
      if (sorte === "def") t += x.map(([a, b]) => `- **${T(a)}** : ${T(b)}\n`).join("").replaceAll("** : ", l === "fr" ? "** : " : "**: ") + "\n";
      if (sorte === "prises") t += x.map(([, a, b]) => `- **${T(a)}** : ${T(b)}\n`).join("").replaceAll("** : ", l === "fr" ? "** : " : "**: ") + "\n";
      if (sorte === "ref") for (const f of new Set(C.genres.map((g) => g.famille))) t += `**${T(f)}** : ${C.genres.filter((g) => g.famille === f).map((g) => T(g.nom)).join(", ")}\n\n`.replace("** : ", l === "fr" ? "** : " : "**: ") + C.genres.filter((g) => g.famille === f).map(bloc).join("");
    }
  }
  writeFileSync(join(ici, fichier(l)), t.trimEnd() + "\n");
}
