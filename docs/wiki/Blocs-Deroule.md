# Blocs : Déroulé

[English](Blocks-Flow.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Pour guider les actions : choisir, attendre, répéter, compter.

[Si… sinon](#si-sinon) · [Séquence](#séquence) · [Attendre](#attendre) · [Répéter](#répéter) · [Bascule](#bascule) · [Pas plus souvent que](#pas-plus-souvent-que) · [Au hasard](#au-hasard) · [Changer une variable](#changer-une-variable) · [Ajouter à une variable](#ajouter-à-une-variable)

## Si… sinon

![Si… sinon](images/fr/block-branche.png)

**Envoie l'action d'un côté ou de l'autre selon la condition.**

Le *si… alors… sinon* des actions. Une action entre, le bloc regarde la condition **à cet instant**, et la renvoie par **Vrai** ou par **Faux**. Laisse un côté sans fil si rien ne doit se passer.

> Exemple : Un impact : éclat orange si le bouclier tient, rouge sinon.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Condition | Oui ou non | oui |

| Sorties | Genre |
|---|---|
| Vrai | Action |
| Faux | Action |

---

## Séquence

![Séquence](images/fr/block-sequence.png)

**Lance les sorties dans l'ordre, au même instant.**

Lance jusqu'à quatre choses avec une seule action, de 1 à 4, dans la même image. Pour laisser du temps entre elles, ajoute **Attendre** après une sortie.

> Exemple : Un seul évènement qui lance un éclat et ajoute 1 à un compteur.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |

| Sorties | Genre |
|---|---|
| 1 | Action |
| 2 | Action |
| 3 | Action |
| 4 | Action |

---

## Attendre

![Attendre](images/fr/block-attendre.png)

**Laisse passer du temps avant la suite. Une action reçue pendant l'attente est ignorée.**

Retient l'action, puis la laisse partir. Pendant l'attente, toute autre action est ignorée : dix impacts de suite ne donnent qu'un seul éclat retardé.

> Exemple : Allumer l'anneau une demi-seconde après le logo.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Secondes | Un nombre | 0,5 |

| Sorties | Genre |
|---|---|
| (résultat) | Action |

---

## Répéter

![Répéter](images/fr/block-repeter.png)

**Lance « Chaque fois » plusieurs fois, puis « Fini ».**

**Chaque fois** part autant de fois que demandé, avec **Secondes entre** entre deux, puis **Fini** part une fois. **Numéro** donne le tour en cours, à partir de 1 : sers-t'en pour changer de couleur à chaque fois. Une nouvelle action recommence le compte.

> Exemple : Trois éclats de suite quand un missile est tiré sur toi.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Fois | Un nombre | 3 |
| Secondes entre | Un nombre | 0,2 |

| Sorties | Genre |
|---|---|
| Chaque fois | Action |
| Fini | Action |
| Numéro | Un nombre |

---

## Bascule

![Bascule](images/fr/block-bascule.png)

**Une fois A, une fois B. « Sur A » retient la position.**

Marche comme un interrupteur : première action par A, deuxième par B, et ainsi de suite. **Sur A** peut alimenter **Actif** directement : un bouton allume et éteint alors une ambiance.

> Exemple : Un même bouton allume puis éteint une ambiance.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |

| Sorties | Genre |
|---|---|
| A | Action |
| B | Action |
| Sur A | Oui ou non |

---

## Pas plus souvent que

![Pas plus souvent que](images/fr/block-limite.png)

**Laisse passer une action, puis bloque les suivantes le temps donné.**

Laisse passer la première action tout de suite, puis bloque les autres pendant **Secondes**. Contrairement à **Attendre**, il n'y a pas de retard. À placer après un évènement qui arrive en rafale, comme les impacts.

> Exemple : Éviter que dix impacts par seconde lancent dix animations.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Secondes | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Action |

---

## Au hasard

![Au hasard](images/fr/block-hasard.png)

**Part par A ou par B, au tirage.**

**Chance de A** va de 0 (toujours B) à 1 (toujours A). Enchaînes-en deux pour choisir entre trois effets.

> Exemple : Alterner deux éclats différents sans ordre prévisible.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Chance de A | Un nombre | 0,5 |

| Sorties | Genre |
|---|---|
| A | Action |
| B | Action |

---

## Changer une variable

![Changer une variable](images/fr/block-mettre.png)

**Garde un nombre en mémoire sous un nom.**

Écrit un nombre sous un nom. Tous les blocs **Variable** du même nom dans ce blueprint le lisent. Les variables restent propres à leur blueprint et sont oubliées au redémarrage de Starled.

> Exemple : Remettre un compteur d'impacts à zéro au décollage.

**Réglages sur le bloc**

- **Nom** : le nom de la variable

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Valeur | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Action |

---

## Ajouter à une variable

![Ajouter à une variable](images/fr/block-ajouter.png)

**Ajoute (ou retire, si négatif) puis reste entre les deux bornes.**

Ajoute au nombre déjà gardé, puis maintient le résultat entre **Minimum** et **Maximum**. Un nombre négatif retire. C'est ainsi que l'on compte des impacts, par exemple.

> Exemple : Compter les impacts reçus, jusqu'à 5.

**Réglages sur le bloc**

- **Nom** : le nom de la variable

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Ajouter | Un nombre | 1 |
| Minimum | Un nombre | 0 |
| Maximum | Un nombre | 10 |

| Sorties | Genre |
|---|---|
| (résultat) | Action |
