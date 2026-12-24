# Blocs : Jeu

[English](Blocks-Game.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Ce que dit le jeu en ce moment. Choisis-en un pendant un test pour lui imposer une valeur.

[État du jeu](#état-du-jeu) · [Effet en cours](#effet-en-cours) · [Valeur du jeu](#valeur-du-jeu) · [Mesure](#mesure) · [Constructeur](#constructeur) · [Nom du vaisseau](#nom-du-vaisseau)

## État du jeu

![État du jeu](images/fr/block-etat.png)

**Vrai tant que l'état dure.**

Le bloc le plus utilisé. Relie-le à **Actif** sur **Allumer** ou **Animer** : la lumière reste tant que l'état dure. Tous les états sont dans [Tout ce que le jeu annonce](Ce-que-le-jeu-annonce.md).

> Exemple : Allumer l'anneau tant que tu es aux commandes.

**Réglages sur le bloc**

- un état, voir [Tout ce que le jeu annonce](Ce-que-le-jeu-annonce.md)

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |

---

## Effet en cours

![Effet en cours](images/fr/block-encours.png)

**Vrai tant qu'un effet ou un autre blueprint joue. « Délai » le garde vrai quelques secondes après la fin.**

Te dit si un autre effet ou blueprint allume des LED en ce moment. Sa sortie rouge est une condition ; **Commence** et **Finit** sont des actions. **Délai** le garde vrai quelques secondes après la fin : utile avec les flashs courts, pour avoir le temps d'appuyer sur un bouton. Un effet caché par un autre plus prioritaire compte quand même ; un effet désactivé, non.

> Exemple : Un bouton qui lance une explosion pendant une alerte missile, et un simple flash sinon.

**Réglages sur le bloc**

- l'effet ou le blueprint à surveiller

| Entrées | Genre | Sans fil |
|---|---|---|
| Délai | Un nombre | 0 |

| Sorties | Genre |
|---|---|
| Commence | Action |
| Finit | Action |
| (résultat) | Oui ou non |

---

## Valeur du jeu

![Valeur du jeu](images/fr/block-valeur.png)

**De 0 à 1 : 1 = plein. « Connue » est faux si le vaisseau ne donne pas cette valeur.**

Une jauge entre 0 (vide) et 1 (plein) : bouclier, coque, carburant, vitesse… Relie-la au **Dosage** de **Mélanger** pour changer une couleur, ou à **Changer d'échelle** pour en faire une vitesse. Certains vaisseaux n'annoncent pas tout : **Connue** est alors faux et la valeur vaut 0.

> Exemple : Faire rougir l'anneau à mesure que le bouclier baisse.

**Réglages sur le bloc**

- une valeur, voir [Tout ce que le jeu annonce](Ce-que-le-jeu-annonce.md)

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |
| Connue | Oui ou non |

---

## Mesure

![Mesure](images/fr/block-mesure.png)

**Battements du cœur par seconde, ou coups par seconde estimés pour l'arme.**

Un rythme, en coups par seconde. Relie-le à **Fois par seconde** sur **Onde** : la lumière bat alors avec le cœur de ton personnage, ou à la cadence estimée de l'arme. Le jeu n'annonce pas les tirs : la cadence est déduite du nom de l'arme.

> Exemple : Faire battre une LED au rythme du cœur de ton personnage.

**Réglages sur le bloc**

- Rythme du cœur · Cadence de tir

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Constructeur

![Constructeur](images/fr/block-marque.png)

**Vrai si le vaisseau vient de ce constructeur.**

Vrai tant que le vaisseau piloté vient de ce constructeur. Combine-le avec **Et** pour réserver un effet à une marque.

> Exemple : Un effet réservé aux vaisseaux Drake.

**Réglages sur le bloc**

- le constructeur

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |

---

## Nom du vaisseau

![Nom du vaisseau](images/fr/block-vaisseau.png)

**Vrai si le nom du vaisseau contient ce texte, par exemple « gladius ».**

Compare le nom interne du vaisseau à ton texte, sans tenir compte des majuscules. *cutlass* vaut pour tous les Cutlass, *cutlass_black* seulement pour le Black. Un texte vide n'est jamais vrai.

> Exemple : Un effet qui ne se joue que dans ton Gladius.

**Réglages sur le bloc**

- texte à chercher dans le nom, par exemple *gladius*

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |
