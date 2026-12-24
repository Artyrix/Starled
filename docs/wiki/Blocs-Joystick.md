# Blocs : Joystick

[English](Blocks-Joystick.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Ce que font tes mains : boutons, manche, curseurs, chapeau, sélecteur à crans. Starled ne fait qu'écouter, le jeu reçoit toujours tout.

[Bouton du joystick](#bouton-du-joystick) · [Axe du joystick](#axe-du-joystick) · [Chapeau](#chapeau) · [Sélecteur à crans](#sélecteur-à-crans)

## Bouton du joystick

![Bouton du joystick](images/fr/block-bouton.png)

**Clique sur Apprendre puis appuie sur le bouton voulu. L'outil le regarde, il n'appuie jamais à ta place.**

Clique sur **Apprendre**, puis appuie sur le bouton du joystick. **Appuyé** et **Relâché** sont des actions ; **Tenu** reste vrai tant que ton doigt est dessus, et peut donc servir de condition. Le jeu reçoit toujours le bouton comme d'habitude.

> Exemple : Changer l'ambiance du cockpit avec un bouton libre du joystick.

**Réglages sur le bloc**

- le bouton à regarder

| Sorties | Genre |
|---|---|
| Appuyé | Action |
| Relâché | Action |
| Tenu | Oui ou non |

---

## Axe du joystick

![Axe du joystick](images/fr/block-axe.png)

**Manche, torsion, curseur… Clique sur Apprendre puis bouge-le. « Position » va de 0 à 1, « Depuis le centre » de −1 à 1.**

Clique sur **Apprendre**, puis bouge ce que tu veux utiliser : manche, torsion, curseur de la base. **Position** va de 0 à 1 et convient à une opacité ou à un mélange de couleurs. **Depuis le centre** va de −1 à 1, avec 0 au milieu : prends-la pour le manche, qui revient toujours au centre. **Zone morte** ignore les petits mouvements autour. Joystick débranché : l'axe est vu au centre. *Depuis la 0.11.0.*

> Exemple : Le curseur de la base règle la luminosité de l'anneau.

**Réglages sur le bloc**

- l'axe à suivre
- **Inverser** : décoché au départ

| Entrées | Genre | Sans fil |
|---|---|---|
| Zone morte | Un nombre | 0,05 |

| Sorties | Genre |
|---|---|
| Position | Un nombre |
| Depuis le centre | Un nombre |

---

## Chapeau

![Chapeau](images/fr/block-chapeau.png)

**Le chapeau de droite de la poignée (40) : une action par direction, et une condition tant qu'elle est tenue. Celui de gauche (30) envoie des boutons : prends « Bouton du joystick ».**

Pour le chapeau de droite de la poignée, marqué 40. Poussé en diagonale, il donne deux directions à la fois. Celui de gauche, marqué 30, envoie de simples boutons (30 appuyé, 31 gauche, 32 haut, 33 droite, 34 bas) : prends **Bouton du joystick** pour lui, comme dans [The Snake?!](Le-Snake.md). *Depuis la 0.11.0.*

> Exemple : La lumière part du côté où tu pousses le chapeau.

**Réglages sur le bloc**

- **Stick** : Gauche · Droite

| Sorties | Genre |
|---|---|
| Haut | Action |
| Droite | Action |
| Bas | Action |
| Gauche | Action |
| Haut tenu | Oui ou non |
| Droite tenue | Oui ou non |
| Bas tenu | Oui ou non |
| Gauche tenue | Oui ou non |

---

## Sélecteur à crans

![Sélecteur à crans](images/fr/block-cran.png)

**Le sélecteur de la base (boutons 20 à 23). Donne son cran, de 1 à 4, même s'il n'a pas bougé depuis le démarrage.**

Le sélecteur en bas à droite de la base est toujours sur un de ses quatre crans. **Cran** donne son numéro à tout moment, même juste après le démarrage. **Change** part quand tu le tournes. Relie **Cran** à **Place** sur un bloc de liste pour donner à chaque cran sa couleur ou sa vitesse. Pour changer tout un ensemble d'effets, [Axes, crans et presets](Axes-crans-presets.md) est plus simple. *Depuis la 0.11.0.*

> Exemple : Une couleur d'anneau différente sur chaque cran.

**Réglages sur le bloc**

- **Stick** : Gauche · Droite

| Sorties | Genre |
|---|---|
| Change | Action |
| Cran | Un nombre |
