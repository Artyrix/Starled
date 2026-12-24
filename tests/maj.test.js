// Mise à jour : ce qui est proposé, et ce qui est refusé. Sans Electron ni réseau.
const { test } = require("node:test");
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { createServer } = require("node:http");
const { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const Module = require("node:module");

const vrai = Module._load;
Module._load = (n, ...a) => (n === "electron" ? { app: { getVersion: () => "0.8.0", getPath: () => tmpdir() } } : vrai(n, ...a));
const { plusRecente, choisir, telecharger } = require("../app/maj.js");

const NOM = "Starled-0.9.0-x86_64.AppImage";
const URL_OK = `https://github.com/Artyrix/Starled/releases/download/v0.9.0/${NOM}`;
const sortie = (x = {}, f = {}) => ({ tag_name: "v0.9.0", draft: false, prerelease: false, assets: [{ name: NOM, size: 10, digest: "sha256:" + "a".repeat(64), browser_download_url: URL_OK, ...f }], ...x });

test("ordre des versions", () => {
  assert.ok(plusRecente("0.10.0", "0.9.9"));
  assert.ok(plusRecente("v1.0.0", "0.99.0"));
  for (const [a, b] of [["0.8.0", "0.8.0"], ["0.7.9", "0.8.0"], ["0.9.0-beta", "0.8.0"], ["presentation-video", "0.8.0"], [undefined, "0.8.0"]]) assert.ok(!plusRecente(a, b));
});

test("propose seulement une version complète et sûre", { skip: process.platform === "win32" }, () => {
  assert.equal(choisir(sortie(), "0.8.0").version, "0.9.0");
  assert.equal(choisir(sortie(), "0.9.0"), null);
  assert.equal(choisir(sortie({ draft: true }), "0.8.0"), null);
  assert.equal(choisir(sortie({ prerelease: true }), "0.8.0"), null);
  assert.equal(choisir(sortie({ assets: [] }), "0.8.0"), null);
  assert.equal(choisir(sortie({}, { digest: null }), "0.8.0"), null);
  assert.equal(choisir(sortie({}, { browser_download_url: "https://exemple.org/" + NOM }), "0.8.0"), null);
  assert.equal(choisir(sortie({}, { browser_download_url: URL_OK.replace("Artyrix", "Autre") }), "0.8.0"), null);
  assert.equal(choisir({ message: "Not Found" }, "0.8.0"), null);
});

test("télécharge, vérifie, et ne garde rien d'abîmé", async () => {
  const corps = Buffer.alloc(300000, "starled");
  const s = createServer((q, r) => (q.url === "/non" ? r.writeHead(500).end() : r.end(corps)));
  await new Promise((ok) => s.listen(0, "127.0.0.1", ok));
  const d = mkdtempSync(join(tmpdir(), "starled-maj-")), dossier = join(d, "t"), base = `http://127.0.0.1:${s.address().port}`;
  const bon = { version: "0.9.0", url: `${base}/oui`, taille: corps.length, somme: createHash("sha256").update(corps).digest("hex") };
  try {
    let vu = 0;
    const f = await telecharger(bon, dossier, (p) => (vu = p));
    assert.deepEqual(readFileSync(f), corps);
    assert.equal(vu, 1);
    if (process.platform !== "win32") assert.ok(statSync(f).mode & 0o100);
    for (const x of [{ somme: "b".repeat(64) }, { taille: corps.length - 1 }, { taille: corps.length + 1 }, { url: `${base}/non` }]) {
      await assert.rejects(telecharger({ ...bon, ...x }, dossier, () => {}));
      assert.deepEqual(readdirSync(dossier), []);
    }
    assert.ok(!existsSync(f));
  } finally {
    s.close();
    rmSync(d, { recursive: true, force: true });
  }
});
