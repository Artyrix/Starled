# Blocs : Logique

[English](Blocks-Logic.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Pour combiner des conditions et choisir entre deux valeurs.

[Et](#et) · [Ou](#ou) · [Non](#non) · [Comparer](#comparer) · [Choisir un nombre](#choisir-un-nombre) · [Choisir une couleur](#choisir-une-couleur)

## Et

![Et](images/fr/block-et.png)

**Vrai si tout est vrai.**

Une entrée sans fil compte comme vraie : tu peux donc en utiliser deux ou trois. Enchaîne plusieurs blocs s'il t'en faut plus.

> Exemple : Alerte seulement si tu es en vol et que le bouclier est bas.

| Entrées | Genre | Sans fil |
|---|---|---|
| A | Oui ou non | oui |
| B | Oui ou non | oui |
| C | Oui ou non | oui |

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |

---

## Ou

![Ou](images/fr/block-ou.png)

**Vrai si au moins un est vrai.**

Une entrée sans fil compte comme fausse. Sert à donner la même réaction à plusieurs situations.

> Exemple : Le même rouge pour un missile ou une coque critique.

| Entrées | Genre | Sans fil |
|---|---|---|
| A | Oui ou non | non |
| B | Oui ou non | non |
| C | Oui ou non | non |

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |

---

## Non

![Non](images/fr/block-non.png)

**Inverse la condition.**

Vrai devient faux, faux devient vrai. Place-le avant **Et** pour dire *et pas* : en vol **et pas** en quantum.

> Exemple : Éteindre un effet pendant le quantum.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Oui ou non | non |

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |

---

## Comparer

![Comparer](images/fr/block-compare.png)

**Compare deux nombres.**

Transforme des nombres en oui/non. A est souvent une valeur du jeu, et B la limite que tu écris. **À peu près égaux** accepte un écart de moins de 0,01.

> Exemple : Savoir si le bouclier est sous 0,3.

**Réglages sur le bloc**

- A plus petit que B · A plus grand que B · À peu près égaux

| Entrées | Genre | Sans fil |
|---|---|---|
| A | Un nombre | 0 |
| B | Un nombre | 0,5 |

| Sorties | Genre |
|---|---|
| (résultat) | Oui ou non |

---

## Choisir un nombre

![Choisir un nombre](images/fr/block-choisir.png)

**Donne A si la condition est vraie, sinon B.**

Un aiguillage pour les nombres. Souvent utilisé pour une vitesse ou une opacité : 5 en combat, 1 sinon.

> Exemple : Une onde rapide en combat, lente le reste du temps.

| Entrées | Genre | Sans fil |
|---|---|---|
| Condition | Oui ou non | non |
| Si vrai | Un nombre | 1 |
| Sinon | Un nombre | 0 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Choisir une couleur

![Choisir une couleur](images/fr/block-choisir_c.png)

**Donne A si la condition est vraie, sinon B.**

Le même aiguillage, pour les couleurs. Pour passer en douceur plutôt que d'un coup, prends **Mélanger**.

> Exemple : Rouge si un missile approche, sinon la couleur du vaisseau.

| Entrées | Genre | Sans fil |
|---|---|---|
| Condition | Oui ou non | non |
| Si vrai | Une couleur | Critique (constructeur) |
| Sinon | Une couleur | Principale (constructeur) |

| Sorties | Genre |
|---|---|
| (résultat) | Une couleur |
