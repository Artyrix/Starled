# Blocs : Couleurs

[English](Blocks-Colors.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Pour fabriquer une couleur. Tout ce qui est ici va vers l'entrée jaune d'un bloc LED.

[Couleur](#couleur) · [Mélanger](#mélanger) · [Arc-en-ciel](#arc-en-ciel) · [Intensité](#intensité)

## Couleur

![Couleur](images/fr/block-couleur.png)

**Couleur fixe, ou du constructeur du vaisseau.**

Utile quand une même couleur part vers plusieurs blocs : tu la changes une fois, tout suit. Une couleur de constructeur change avec le vaisseau.

> Exemple : Une même couleur envoyée à plusieurs blocs.

**Réglages sur le bloc**

- la couleur

| Sorties | Genre |
|---|---|
| (résultat) | Une couleur |

---

## Mélanger

![Mélanger](images/fr/block-melange.png)

**0 donne A, 1 donne B, entre les deux un mélange.**

**Dosage** décide du mélange : 0 donne A, 1 donne B, 0,5 moitié-moitié. Relie une valeur du jeu et la couleur te dit l'état du vaisseau ; relie une **Onde** et elle bat.

> Exemple : Passer du bleu au rouge selon le bouclier.

| Entrées | Genre | Sans fil |
|---|---|---|
| A | Une couleur | Critique (constructeur) |
| B | Une couleur | Principale (constructeur) |
| Dosage | Un nombre | 0,5 |

| Sorties | Genre |
|---|---|
| (résultat) | Une couleur |

---

## Arc-en-ciel

![Arc-en-ciel](images/fr/block-teinte.png)

**Fabrique une couleur. La teinte fait le tour des couleurs de 0 à 1.**

**Teinte** parcourt l'arc-en-ciel : 0 rouge, 0,33 vert, 0,66 bleu, 1 de nouveau rouge. **Saturation** à 0 donne du blanc, **Intensité** à 0 du noir.

> Exemple : Avec la position de la LED, un arc-en-ciel sur l'anneau.

| Entrées | Genre | Sans fil |
|---|---|---|
| Teinte | Un nombre | 0 |
| Saturation | Un nombre | 1 |
| Intensité | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Une couleur |

---

## Intensité

![Intensité](images/fr/block-intensite.png)

**Assombrit une couleur : 1 = telle quelle, 0 = éteinte.**

Assombrit une couleur en gardant sa teinte. À ne pas confondre avec **Opacité** sur **Allumer**, qui laisse voir les effets du dessous.

> Exemple : Garder la couleur du vaisseau, mais très tamisée.

| Entrées | Genre | Sans fil |
|---|---|---|
| Couleur | Une couleur | Principale (constructeur) |
| Intensité | Un nombre | 0,5 |

| Sorties | Genre |
|---|---|
| (résultat) | Une couleur |
