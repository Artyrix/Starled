# Blocs : LED

[English](Blocks-LEDs.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Là où finissent les scripts : ce que montrent vraiment les joysticks.

[Position de la LED](#position-de-la-led) · [Allumer](#allumer) · [Animer](#animer) · [Jouer une fois](#jouer-une-fois)

## Position de la LED

![Position de la LED](images/fr/block-led.png)

**Où se trouve la LED en train d'être calculée : l'effet peut changer d'une LED à l'autre.**

Le bloc qui met les effets en mouvement. **Allumer** calcule sa couleur une fois par LED ; ce bloc dit de quelle LED il s'agit. **Autour de l'anneau** va de 0 à 1 dans le sens des aiguilles d'une montre, depuis le haut ; **Gauche → droite** et **Avant → pilote** donnent la place sur la base ; **Stick droit** distingue les deux joysticks. Il n'a de sens que s'il mène à **Allumer**.

> Exemple : Reliée au décalage d'une onde, la lumière tourne autour de l'anneau.

| Sorties | Genre |
|---|---|
| Autour de l'anneau | Un nombre |
| Gauche → droite | Un nombre |
| Avant → pilote | Un nombre |
| Distance au manche | Un nombre |
| Stick droit | Oui ou non |

---

## Allumer

![Allumer](images/fr/block-allumer.png)

**Colore les LED tant que « Actif » est vrai. Tout ce qui y arrive est calculé LED par LED.**

Là où finissent la plupart des blueprints. Choisis les LED et le joystick, puis donne-lui une couleur. **Opacité** sous 1 laisse voir les effets du dessous. Si plusieurs blocs peignent la même LED, la **Couche** la plus haute gagne.

> Exemple : Le dernier bloc de la plupart des blueprints : il pose ta couleur sur les LED choisies.

**Réglages sur le bloc**

- **LED** : groupes ou LED seules ; un double-clic ne garde qu'un groupe
- **Stick** : Les deux · Gauche · Droite
- **Couche** : la plus haute est peinte par-dessus

| Entrées | Genre | Sans fil |
|---|---|---|
| Actif | Oui ou non | oui |
| Couleur | Une couleur | Principale (constructeur) |
| Opacité | Un nombre | 1 |

---

## Animer

![Animer](images/fr/block-animer.png)

**Joue une animation tant que « Actif » est vrai.**

Joue une animation toute prête, ou une des tiennes, tant qu'**Actif** est vrai. **Vitesse** est le nombre de répétitions par seconde. **Valeur suivie** pilote les jauges : relies-y le bouclier et choisis **Jauge**.

> Exemple : Une rotation sur l'anneau tant que le quantum charge.

**Réglages sur le bloc**

- l'animation, toute prête ou à toi
- **LED** : groupes ou LED seules ; un double-clic ne garde qu'un groupe
- **Stick** : Les deux · Gauche · Droite
- **Couche** : la plus haute est peinte par-dessus

| Entrées | Genre | Sans fil |
|---|---|---|
| Actif | Oui ou non | oui |
| Couleur 1 | Une couleur | Accent 1 (constructeur) |
| Couleur 2 | Une couleur | Principale 15 % (constructeur) |
| Couleur 3 | Une couleur | aucune |
| Vitesse | Un nombre | 1 |
| Valeur suivie | Un nombre | 1 |
| Opacité | Un nombre | 1 |

---

## Jouer une fois

![Jouer une fois](images/fr/block-jouer.png)

**Lance une animation pendant la durée donnée, puis « Fini ».**

Il lui faut une action (fil blanc), pas un état. L'animation dure **Secondes**, puis **Fini** part : relie-le à un autre bloc pour enchaîner. **Arrêter** la coupe. Une nouvelle action la reprend au début.

> Exemple : Un flash bref à chaque impact, puis plus rien.

**Réglages sur le bloc**

- l'animation, toute prête ou à toi
- **LED** : groupes ou LED seules ; un double-clic ne garde qu'un groupe
- **Stick** : Les deux · Gauche · Droite
- **Couche** : la plus haute est peinte par-dessus

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Arrêter | Action | – |
| Secondes | Un nombre | 0,6 |
| Couleur 1 | Une couleur | Vive (constructeur) |
| Couleur 2 | Une couleur | aucune |
| Couleur 3 | Une couleur | aucune |
| Vitesse | Un nombre | 1 |
| Valeur suivie | Un nombre | 1 |
| Opacité | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| Fini | Action |
| En cours | Oui ou non |
