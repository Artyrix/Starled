# Les fils et les gestes

[English](Wires-and-controls.md) · **Français**

Un blueprint se lit de gauche à droite : ce qui se passe, ce que tu en fais, puis les LED. Une prise ne se branche que sur une prise du même genre.

| Prise | Sens |
|---|---|
| ⬜ Action | Blanc. Une impulsion, à un instant précis : « fais-le maintenant ». |
| 🔴 Oui ou non | Rouge. Vrai ou faux, à chaque instant. |
| 🟢 Un nombre | Vert. Souvent de 0 à 1 : 0 = vide ou éteint, 1 = plein. |
| 🟡 Une couleur | Jaune. Fixe, ou celle du constructeur de ton vaisseau. |

Rouge et vert vont ensemble : vrai vaut 1, faux vaut 0, et un nombre au-dessus de 0,5 compte comme vrai. Une entrée sans fil garde la valeur écrite dans le bloc.

| Geste | |
|---|---|
| **Relier** | Tire d'une prise à l'autre. Lâche dans le vide : Starled propose les blocs qui conviennent. |
| **Couper un fil** | Alt + clic sur le fil. |
| **Se déplacer** | Clic droit maintenu, ou espace. Molette pour zoomer, F pour tout voir. |
| **Copier des blocs** | Entoure-les à la souris, puis Ctrl+C et Ctrl+V, ou Ctrl+D pour dupliquer. |
| **Agrandir les joysticks** | Tire le bord gauche de leur volet. Double-clic dessus pour revenir à la taille de départ. |

## Action ou valeur ?

C'est la seule vraie difficulté, prends une minute pour la lire.

- Une **action** (blanc) est un moment. *Un impact vient d'arriver.* Elle traverse les blocs l'un après l'autre, puis c'est fini. **Jouer une fois** en a besoin.
- Une **valeur** (rouge, vert, jaune) est toujours là. *Le bouclier est à 0,4.* Elle est recalculée à chaque image. **Allumer** et **Animer** en ont besoin.

| Tu as | Tu veux | Prends |
|---|---|---|
| une condition | une action quand elle change | **Condition qui bascule** |
| une action | une condition qui dure | **Bascule**, ou une variable |

## Ce que Starled refuse

- **Deux prises de genres différents.** Une couleur ne va pas sur un nombre.
- **Deux fils de valeur sur la même entrée.** Le nouveau remplace l'ancien. Une entrée d'action en accepte autant que tu veux.
- **Une valeur qui dépend d'elle-même.** Pour garder un nombre d'une image à l'autre, prends une variable.
