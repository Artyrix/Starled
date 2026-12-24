// Seule porte entre les pages et l'application : quelques appels, rien d'autre de Node.
const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("starled", {
  fenetre: (quoi) => ipcRenderer.invoke("fenetre", quoi),
  etat: () => ipcRenderer.invoke("etat"),
  suivre: (f) => ipcRenderer.on("etat", (_e, x) => f(x)),
  suivreLangue: (f) => ipcRenderer.on("langue", (_e, x) => f(x)),
  maj: (quoi) => ipcRenderer.invoke("maj", quoi),
  suivreMaj: (f) => ipcRenderer.on("maj", (_e, x) => f(x)),
  editeur: (vue) => ipcRenderer.invoke("editeur", vue),
  autoriser: () => ipcRenderer.invoke("autoriser"),
  reprendre: () => ipcRenderer.invoke("reprendre"),
  demarrage: (oui) => ipcRenderer.invoke("demarrage", oui),
  suivreIncident: (f) => ipcRenderer.on("incident", (_e, x) => f(x)),
  incident: (quoi) => ipcRenderer.invoke("incident", quoi),
  journal: (quoi) => ipcRenderer.invoke("journal", quoi),
  cacher: () => ipcRenderer.invoke("cacher"),
  quitter: () => ipcRenderer.invoke("quitter"),
});
