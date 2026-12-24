# Blocs : Nombres

[English](Blocks-Numbers.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Pour transformer des valeurs avant de les envoyer à une couleur ou une vitesse.

[Variable](#variable) · [Calcul](#calcul) · [Fonction](#fonction) · [Changer d'échelle](#changer-déchelle) · [Adoucir](#adoucir)

## Variable

![Variable](images/fr/block-lire.png)

**Un nombre gardé en mémoire. Règle-le au curseur, ou branche un fil sur « Valeur » pour qu'il suive un résultat.**

Trois façons de s'en servir. **À la main** : bouge le curseur, la valeur suit en direct ; les deux petits nombres règlent ses extrémités. **Avec un fil** sur **Valeur** : elle suit un résultat et le curseur bouge tout seul. **Par des actions** : **Changer une variable** et **Ajouter à une variable** y écrivent. Deux blocs du même nom sont la même variable.

> Exemple : Un curseur qui règle la vitesse d'une onde, ou le compteur d'impacts affiché sur l'anneau.

**Réglages sur le bloc**

- le nom de la variable
- **Minimum** : extrémité du curseur (0 au départ)
- **Maximum** : extrémité du curseur (1 au départ)

| Entrées | Genre | Sans fil |
|---|---|---|
| Valeur | Un nombre | 0 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Calcul

![Calcul](images/fr/block-calcul.png)

**Opération entre deux nombres.**

Huit opérations. **A × B** entre deux ondes donne un battement irrégulier ; **Reste de A ÷ B** fait tourner un nombre en boucle. Diviser par 0 donne 0.

> Exemple : Multiplier deux ondes pour un battement irrégulier.

**Réglages sur le bloc**

- A + B · A − B · A × B · A ÷ B · Le plus petit · Le plus grand · Reste de A ÷ B · A puissance B

| Entrées | Genre | Sans fil |
|---|---|---|
| A | Un nombre | 0 |
| B | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Fonction

![Fonction](images/fr/block-fonction.png)

**Transforme un nombre.**

**1 − x** est la plus utile : elle change *plein* en *vide*, pour qu'une lumière grandisse quand une jauge baisse. **Départ et arrivée doux** adoucit un mouvement entre 0 et 1.

> Exemple : Avec 1 − x, une LED s'allume quand la jauge se vide.

**Réglages sur le bloc**

- 1 − x · Sans le signe · Arrondi · Arrondi en dessous · Racine carrée · Départ et arrivée doux · Sinus (1 = un tour) · Après la virgule

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Un nombre | 0 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Changer d'échelle

![Changer d'échelle](images/fr/block-plage.png)

**Ramène un nombre d'une plage à une autre, sans en sortir.**

Se lit : *quand le nombre va de … à …, donne … à …*. Exemple : de 0 à 1, vers 5 à 0,4, donne une onde qui bat vite quand le bouclier est vide et lentement quand il est plein. Le résultat ne sort jamais de la plage d'arrivée.

> Exemple : Passer d'un bouclier de 0 à 1 à une vitesse de 5 à 0,4.

| Entrées | Genre | Sans fil |
|---|---|---|
| Nombre | Un nombre | 0 |
| De | Un nombre | 0 |
| à | Un nombre | 1 |
| Vers | Un nombre | 0 |
| à | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Adoucir

![Adoucir](images/fr/block-lisser.png)

**Suit le nombre avec du retard, au lieu de sauter.**

Le nombre rattrape sa cible en **Secondes** environ. Place-le entre une valeur du jeu et une couleur : un impact glisse au lieu de sauter.

> Exemple : Une jauge qui glisse au lieu de sauter à chaque impact.

| Entrées | Genre | Sans fil |
|---|---|---|
| Nombre | Un nombre | 0 |
| Secondes | Un nombre | 0,3 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |
