/* Traduction, au moment de l'affichage. Le français est la langue de base et sert de clé ; chaque
   autre langue est un fichier langues/<code>.json. « {0} » tient la place d'un texte variable, lui
   aussi traduit s'il est connu. Un texte absent reste tel quel : les noms donnés par le joueur. */
const LANGUES = { fr: "Français", en: "English", de: "Deutsch", es: "Español" };

function traducteur(dico) {
  if (!dico) return (s) => s;
  const memo = new Map(), modeles = [];
  for (const [k, v] of Object.entries(dico)) {
    if (!/\{\d\}/.test(k)) continue;
    const ordre = [];
    const r = k.split(/\{(\d)\}/).map((x, i) => (i % 2 ? (ordre.push(x), "([^]+?)") : x.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))).join("");
    modeles.push({ r: new RegExp(`^${r}$`), v, ordre, n: k.replace(/\{\d\}/g, "").length });
  }
  modeles.sort((a, b) => b.n - a.n); // le plus précis d'abord
  const chercher = (s) => {
    if (Object.hasOwn(dico, s)) return dico[s];
    for (const m of modeles) {
      const x = m.r.exec(s);
      if (x) return m.v.replace(/\{(\d)\}/g, (_, n) => traduire(x[m.ordre.indexOf(n) + 1]));
    }
    return s;
  };
  function traduire(s) {
    if (typeof s !== "string" || !/\p{L}|%/u.test(s)) return s;
    let t = memo.get(s);
    if (t === undefined) {
      const [, a, m, b] = /^(\s*)([^]*?)(\s*)$/.exec(s);
      t = a + chercher(m) + b;
      if (memo.size > 5000) memo.clear();
      memo.set(s, t);
    }
    return t;
  }
  return traduire;
}

/** « auto » : la première langue du système que Starled connaît, sinon l'anglais. */
function choisirLangue(reglage, systeme) {
  if (LANGUES[reglage]) return reglage;
  return systeme.map((l) => l.slice(0, 2).toLowerCase()).find((l) => LANGUES[l]) ?? "en";
}

if (typeof module !== "undefined") module.exports = { LANGUES, traducteur, choisirLangue };
