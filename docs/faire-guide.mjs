// Écrit docs/guide*.md (guide de l'application, src/page/guide.js) et docs/wiki/ (docs/wiki-textes.mjs),
// avec la liste des blocs et des signaux que donne le moteur.
// Après une compilation : node docs/faire-guide.mjs
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DETAILS, FAMILLES, PAGES, RECETTES } from "./wiki-textes.mjs";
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

/* ---------- Wiki ---------- */
const nomPage = (id, k) => PAGES.find((p) => p[0] === id)[1 + k][0];
const manque = [];
for (const [k, l] of ["en", "fr"].entries()) {
  const T = traducteur(l === "fr" ? null : JSON.parse(readFileSync(join(R, "app/langues", `${l}.json`), "utf8")));
  const X = (en, fr) => (l === "en" ? en : fr), P = l === "fr" ? " : " : ": ";
  const image = (n, alt = "") => {
    if (!existsSync(join(ici, "wiki/images", l, `${n}.png`))) manque.push(`${l}/${n}`);
    return `![${alt}](images/${l}/${n}.png)`;
  };
  const lien = (id) => `[${PAGES.find((p) => p[0] === id)[1 + k][1]}](${nomPage(id, k)}.md)`;
  const role = (v) => {
    if (!v) return X("none", "aucune");
    if (v[0] !== "@") return `\`${v}\``;
    const [r, p] = v.slice(1).split(":");
    return `${T(C.roles.find((x) => x[0] === r)[1])}${p ? ` ${p} %` : ""} (${X("manufacturer", "constructeur")})`;
  };
  const vaut = (t, v) => (t === "x" ? "–" : t === "b" ? (+v ? X("yes", "oui") : X("no", "non")) : t === "c" ? role(v) : v.replace(".", X(".", ",")));
  const pose = (t) => t.replace(/‹([^›]+)›/g, (_, x) => `**${T(x).replace(" ▾", "")}**`).replace(/\{\{lien:(\w+)\}\}/g, (_, x) => lien(x)).replace(/\{\{image:([\w-]+)\}\}/g, (_, x) => image(x));
  const reglage = ([, nom, sorte, v]) => {
    const n = nom ? `**${T(nom)}**` : null, dit = (t) => `- ${n ? n + P : ""}${t}\n`;
    if (sorte.startsWith("choix:")) {
      const c = sorte.slice(6).split("|").map((x) => { const i = x[0] === "=" ? 1 : x.indexOf("="); return T(x.slice(i + 1)); });
      return dit(c.join(" · "));
    }
    return dit({
      "signal:p": X("an event, see ", "un évènement, voir ") + lien("signals"), "signal:e": X("a state, see ", "un état, voir ") + lien("signals"), "signal:v": X("a value, see ", "une valeur, voir ") + lien("signals"),
      bouton: X("the button to watch", "le bouton à regarder"), axe: X("the axis to follow", "l'axe à suivre"), liste: X("the name of the list", "le nom de la liste"), effet: X("the effect or blueprint to watch", "l'effet ou le blueprint à surveiller"), marque: X("the manufacturer", "le constructeur"), texte: X(`text to look for in the name, *${v}* for example`, `texte à chercher dans le nom, par exemple *${v}*`),
      var: X("the name of the variable", "le nom de la variable"), borne: X(`end of the slider (${v} at first)`, `extrémité du curseur (${v} au départ)`), coche: +v ? X("ticked at first", "coché au départ") : X("not ticked at first", "décoché au départ"), couleur: X("the color", "la couleur"), anim: X("the animation, ready-made or yours", "l'animation, toute prête ou à toi"),
      zones: X("groups, or single LEDs; double-click keeps only one group", "groupes ou LED seules ; un double-clic ne garde qu'un groupe"), entier: X("the highest is painted on top", "la plus haute est peinte par-dessus"), note: X("your text, up to 400 characters", "ton texte, jusqu'à 400 caractères"),
    }[sorte]);
  };
  const bloc = (g) => {
    const [en, fr] = DETAILS[g.id];
    let t = `## ${T(g.nom)}\n\n${image(`block-${g.id}`, T(g.nom))}\n\n**${T(g.aide)}**\n\n${pose(X(en, fr))}\n\n> ${T(`Exemple : ${EXEMPLES[g.id]}`)}\n\n`;
    if (g.reglages.length) t += `**${X("Settings on the block", "Réglages sur le bloc")}**\n\n${g.reglages.map(reglage).join("")}\n`;
    if (g.entrees.length) t += `| ${T("Entrées")} | ${X("Kind", "Genre")} | ${X("Without a wire", "Sans fil")} |\n|---|---|---|\n${g.entrees.map((e) => `| ${T(e[1]) || X("(first socket)", "(première prise)")} | ${T(TYPES[e[2]])} | ${vaut(e[2], e[3])} |\n`).join("")}\n`;
    if (g.sorties.length) t += `| ${T("Sorties")} | ${X("Kind", "Genre")} |\n|---|---|\n${g.sorties.map((s) => `| ${T(s[1]) || X("(result)", "(résultat)")} | ${T(TYPES[s[2]])} |\n`).join("")}\n`;
    return t;
  };
  const familles = Object.entries(FAMILLES), pageF = (f) => FAMILLES[f][k];
  const de = (f) => C.genres.filter((g) => g.famille === f);
  const ancre = (t) => t.toLowerCase().replace(/[^\p{L}\p{N} -]/gu, "").replaceAll(" ", "-");
  const parties = {
    nombre: () => `${C.genres.length}`,
    familles: () => familles.map(([f, x]) => `### [${T(f)}](${pageF(f)}.md)\n\n${x[2 + k]}\n\n| ${X("Block", "Bloc")} | ${X("What it does", "Ce qu'il fait")} |\n|---|---|\n${de(f).map((g) => `| [${T(g.nom)}](${pageF(f)}.md#${ancre(T(g.nom))}) | ${T(g.aide)} |\n`).join("")}`).join("\n"),
    recettes: () => C.modeles.map((m, i) => `## ${T(m.nom)}\n\n${image(`recipe-${i + 1}`, T(m.nom))}\n\n${pose(RECETTES[m.nom.replaceAll("’", "'")][k])}`).join("\n\n"),
    signaux: () => [["p", X("Events: they happen once", "Évènements : ils arrivent une fois")], ["e", X("States: true for as long as they last", "États : vrais tant qu'ils durent")], ["v", X("Values: from 0 to 1", "Valeurs : de 0 à 1")]]
      .map(([t, n]) => `## ${n}\n\n${C.signaux.filter((s) => s[1] === t).map((s) => `- ${T(s[2])}`).join("\n")}`).join("\n\n"),
    "guide:fils": () => GUIDE.find((c) => c[0] === "fils")[2].map(([s, x]) => (s === "p" ? T(x) : s === "prises" ? `| ${X("Socket", "Prise")} | ${X("Meaning", "Sens")} |\n|---|---|\n${x.map(([t, a, b]) => `| ${{ x: "⬜", b: "🔴", n: "🟢", c: "🟡" }[t]} ${T(a)} | ${T(b)} |`).join("\n")}` : `| ${X("Gesture", "Geste")} | |\n|---|---|\n${x.map(([a, b]) => `| **${T(a)}** | ${T(b)} |`).join("\n")}`)).join("\n\n"),
  };
  const ecrit = (nom, t) => writeFileSync(join(ici, "wiki", `${nom}.md`), t.trimEnd() + "\n");
  const autre = (en, fr) => (l === "en" ? `**English** · [Français](${fr}.md)` : `[English](${en}.md) · **Français**`);
  for (const p of PAGES) {
    const [nom, titre, texte] = p[1 + k];
    let t = pose(texte.replace(/\{\{([\w]+(?::fils)?)\}\}/g, (m, x) => parties[x]?.() ?? m));
    ecrit(nom, p[0] === "home" ? `# ${titre}\n\n${t}` : `# ${titre}\n\n${autre(p[1][0], p[2][0])}\n\n${t}`);
  }
  for (const [f, x] of familles)
    ecrit(x[k], `# ${X("Blocks: ", "Blocs : ")}${T(f)}\n\n${autre(x[0], x[1])} · ${lien("blocks")}\n\n${x[2 + k]}\n\n${de(f).length > 1 ? de(f).map((g) => `[${T(g.nom)}](#${ancre(T(g.nom))})`).join(" · ") + "\n\n" : ""}${de(f).map(bloc).join("---\n\n")}`);
}
// Menu de côté, commun aux deux langues.
const menu = (k) => PAGES.map((p) => `- [${p[1 + k][1]}](${p[1 + k][0]}.md)` + (p[0] !== "blocks" ? "" : "\n" + Object.entries(FAMILLES).map(([f, x]) => `  - [${k ? f : JSON.parse(readFileSync(join(R, "app/langues/en.json"), "utf8"))[f]}](${x[k]}.md)`).join("\n"))).join("\n");
writeFileSync(join(ici, "wiki/_Sidebar.md"), `### English\n\n${menu(0)}\n\n### Français\n\n${menu(1)}\n`);
writeFileSync(join(ici, "wiki/_Footer.md"), "[Starled](https://github.com/Artyrix/Starled) · [Download / Télécharger](https://github.com/Artyrix/Starled/releases/latest) · [Issues](https://github.com/Artyrix/Starled/issues)\n\nUnofficial fan project, not affiliated with Cloud Imperium Games or Thrustmaster.\n");
const oubli = C.genres.filter((g) => !DETAILS[g.id] || !EXEMPLES[g.id]).map((g) => g.id);
if (oubli.length || manque.length) console.warn("Il manque :", ...oubli, ...manque);
