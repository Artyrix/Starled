# Blocs : Temps

[English](Blocks-Time.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Ce qui bouge tout seul : c'est de là que vient l'animation.

[Onde](#onde) · [Vacillement](#vacillement) · [Chronomètre](#chronomètre)

## Onde

![Onde](images/fr/block-onde.png)

**Va et vient entre 0 et 1. Le décalage permet de faire courir l'onde sur les LED.**

Le cœur de la plupart des animations : un nombre qui va et vient entre 0 et 1. Relie-la à **Opacité**, **Intensité** ou **Dosage**. Relie **Autour de l'anneau** à **Décalage** et la lumière tourne. Les cinq formes : **Douce** respire, **Triangle** monte et descend régulièrement, **Monte puis retombe** grimpe puis tombe, **Éclat qui s'éteint** éclate puis faiblit, **Tout ou rien** clignote.

> Exemple : Faire respirer une LED, ou courir une lumière sur l'anneau.

**Réglages sur le bloc**

- Douce · Triangle · Monte puis retombe · Éclat qui s'éteint · Tout ou rien

| Entrées | Genre | Sans fil |
|---|---|---|
| Fois par seconde | Un nombre | 1 |
| Décalage | Un nombre | 0 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Vacillement

![Vacillement](images/fr/block-bruit.png)

**Nombre au hasard entre 0 et 1, qui change en douceur. Différent sur chaque LED si « Par LED » est coché.**

Au hasard mais en douceur : parfait pour une flamme, un néon fatigué ou un cockpit abîmé. Avec **Par LED** coché, chaque LED vacille à sa façon ; sinon, elles bougent ensemble.

> Exemple : Un feu de camp, ou un néon abîmé quand la coque est basse.

**Réglages sur le bloc**

- **Par LED** : coché au départ

| Entrées | Genre | Sans fil |
|---|---|---|
| Fois par seconde | Un nombre | 4 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Chronomètre

![Chronomètre](images/fr/block-chrono.png)

**Secondes écoulées depuis que la condition est vraie, sinon 0.**

Compte les secondes tant que la condition est vraie, et retombe à 0 quand elle s'arrête. Suivi de **Changer d'échelle** (de 0 à 3 secondes, vers 0 à 1), il fait monter une lumière pendant que tu tires.

> Exemple : Une lumière qui monte peu à peu pendant que tu tires.

| Entrées | Genre | Sans fil |
|---|---|---|
| Condition | Oui ou non | oui |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |
