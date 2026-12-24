// Chaque langue a les mêmes textes, avec les mêmes places variables, et se traduit sans se mordre la queue.
const { test } = require("node:test");
const assert = require("node:assert");
const { readdirSync, readFileSync } = require("node:fs");
const { join } = require("node:path");
const { LANGUES, traducteur, choisirLangue } = require("../app/langue.js");

const D = join(__dirname, "..", "app", "langues");
const dicos = Object.fromEntries(readdirSync(D).map((f) => [f.slice(0, -5), JSON.parse(readFileSync(join(D, f), "utf8"))]));
const places = (s) => [...s.matchAll(/\{\d\}/g)].map((x) => x[0]).sort().join();

test("chaque langue est complète", () => {
  assert.deepEqual(["fr", ...Object.keys(dicos)].sort(), Object.keys(LANGUES).sort());
  const cles = Object.keys(dicos.en).sort();
  for (const [l, d] of Object.entries(dicos)) {
    assert.deepEqual(Object.keys(d).sort(), cles, l);
    for (const [k, v] of Object.entries(d)) assert.ok(v.trim() && places(k) === places(v), `${l} : ${k}`);
  }
});

test("les textes variables sont traduits, ceux du joueur gardés", () => {
  const t = traducteur(dicos.en);
  assert.equal(t("Refusé : « Rayon de récupération » : il faut 1 à 6 couleurs"), "Refused: “Salvage beam”: 1 to 6 colors are required");
  assert.equal(t("Étape 3 sur 12"), "Step 3 of 12");
  assert.equal(t("Mon beau radar"), "Mon beau radar");
  assert.equal(t(" Démarrer avec la session"), " Start with the session");
  assert.equal(traducteur(null)("Vol"), "Vol");
});

// « Nombre » : faux ami, le « nom » espagnol est le « nombre » français.
test("retraduire ne change rien", () => {
  for (const [l, d] of Object.entries(dicos)) {
    const t = traducteur(d);
    for (const v of Object.values(d)) if (!v.includes("{") && v !== "Nombre") assert.equal(t(v), v, `${l} : ${v}`);
  }
});

test("la langue du système, sinon l'anglais", () => {
  assert.equal(choisirLangue("auto", ["it-IT", "de-AT"]), "de");
  assert.equal(choisirLangue("auto", ["ja-JP"]), "en");
  assert.equal(choisirLangue("fr", ["en-US"]), "fr");
});

test("le guide est traduit", () => {
  const { GUIDE, EXEMPLES } = require("../src/page/guide.js");
  const textes = [];
  const lire = (x) => (Array.isArray(x) ? x.forEach(lire) : textes.push(x));
  for (const [, t, l] of GUIDE) lire([t, l.map(([, x]) => x ?? [])]);
  lire(Object.values(EXEMPLES));
  for (const [l, d] of Object.entries(dicos)) for (const t of textes) assert.ok(t.length === 1 || Object.hasOwn(d, t), `${l} : ${t}`);
});
