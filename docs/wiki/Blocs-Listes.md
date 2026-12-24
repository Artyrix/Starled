# Blocs : Listes

[English](Blocks-Lists.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Pour choisir entre plusieurs valeurs, ou en retenir toute une série. Les places se comptent à partir de 1.

[Avancer dans une liste](#avancer-dans-une-liste) · [Aiguiller](#aiguiller) · [Nombre dans une liste](#nombre-dans-une-liste) · [Couleur dans une liste](#couleur-dans-une-liste) · [Ajouter à une liste](#ajouter-à-une-liste) · [Retirer d'une liste](#retirer-dune-liste) · [Lire une liste](#lire-une-liste)

## Avancer dans une liste

![Avancer dans une liste](images/fr/block-rang.png)

**Pour une molette qui fait un appui à chaque cran : retient la place où tu en es, de 1 au nombre de places.**

La molette en bas à gauche de la base n'a pas de position à elle : chaque cran est un court appui sur le bouton 9 ou 10. Ce bloc compte à sa place. Relie un bouton à **Suivant**, l'autre à **Précédent**, et sers-toi de **Place** avec une liste. **Repartir au début** décide de ce qui se passe après la dernière. *Depuis la 0.11.0.*

> Exemple : Faire défiler tes couleurs préférées avec la molette.

**Réglages sur le bloc**

- **Repartir au début** : coché au départ

| Entrées | Genre | Sans fil |
|---|---|---|
| Suivant | Action | – |
| Précédent | Action | – |
| Revenir à 1 | Action | – |
| Nombre de places | Un nombre | 4 |

| Sorties | Genre |
|---|---|
| Change | Action |
| Place | Un nombre |

---

## Aiguiller

![Aiguiller](images/fr/block-aiguille.png)

**Envoie l'action vers la sortie qui porte ce numéro.**

Comme **Si… sinon**, avec huit sorties au lieu de deux. L'action part par la sortie dont le numéro est sur **Place** ; en dehors de 1 à 8, rien ne part. *Depuis la 0.11.0.*

> Exemple : Une animation différente pour chaque cran du sélecteur.

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Place | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| 1 | Action |
| 2 | Action |
| 3 | Action |
| 4 | Action |
| 5 | Action |
| 6 | Action |
| 7 | Action |
| 8 | Action |

---

## Nombre dans une liste

![Nombre dans une liste](images/fr/block-parmi.png)

**Donne le nombre rangé à cette place.**

Huit nombres rangés, et **Place** en choisit un. En dessous de 1 il donne le premier, au-dessus de 8 le dernier. Chaque ligne peut aussi recevoir un fil. *Depuis la 0.11.0.*

> Exemple : Lent, moyen, rapide : une vitesse d'onde par cran.

| Entrées | Genre | Sans fil |
|---|---|---|
| Place | Un nombre | 1 |
| 1 | Un nombre | 1 |
| 2 | Un nombre | 2 |
| 3 | Un nombre | 3 |
| 4 | Un nombre | 4 |
| 5 | Un nombre | 5 |
| 6 | Un nombre | 6 |
| 7 | Un nombre | 7 |
| 8 | Un nombre | 8 |

| Sorties | Genre |
|---|---|
| (résultat) | Un nombre |

---

## Couleur dans une liste

![Couleur dans une liste](images/fr/block-parmi_c.png)

**Donne la couleur rangée à cette place.**

La même chose avec des couleurs. Relié à **Sélecteur à crans**, il donne une couleur par cran. Avec **Position de la LED**, il peut même donner une couleur par LED. *Depuis la 0.11.0.*

> Exemple : Bleu en croisière, rouge en combat, vert en minage.

| Entrées | Genre | Sans fil |
|---|---|---|
| Place | Un nombre | 1 |
| 1 | Une couleur | Principale (constructeur) |
| 2 | Une couleur | Accent 1 (constructeur) |
| 3 | Une couleur | Vive (constructeur) |
| 4 | Une couleur | Critique (constructeur) |
| 5 | Une couleur | aucune |
| 6 | Une couleur | aucune |
| 7 | Une couleur | aucune |
| 8 | Une couleur | aucune |

| Sorties | Genre |
|---|---|
| (résultat) | Une couleur |

---

## Ajouter à une liste

![Ajouter à une liste](images/fr/block-l_ajoute.png)

**Range un nombre dans une liste qui grandit, jusqu'à 200 nombres.**

Une vraie liste, qui grandit à mesure que tu y ajoutes. Tous les blocs qui portent le même nom travaillent sur la même liste, dans ce blueprint. Au-delà de 200 nombres, les ajouts sont ignorés. Comme les variables, les listes sont vides à chaque démarrage. *Depuis la 0.11.0.*

> Exemple : Retenir les LED touchées l'une après l'autre.

**Réglages sur le bloc**

- **Nom** : le nom de la liste
- À la fin · Au début

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |
| Nombre | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Action |

---

## Retirer d'une liste

![Retirer d'une liste](images/fr/block-l_retire.png)

**Enlève un nombre de la liste, ou la vide. « Retiré » garde le dernier nombre enlevé.**

Enlève le premier nombre, le dernier, ou tout. Ajouter à la fin et retirer le premier permet de ne garder que les derniers évènements. L'action continue même si la liste était déjà vide. *Depuis la 0.11.0.*

> Exemple : Oublier le plus ancien des cinq derniers impacts.

**Réglages sur le bloc**

- **Nom** : le nom de la liste
- Le premier · Le dernier · Tout

| Entrées | Genre | Sans fil |
|---|---|---|
| (première prise) | Action | – |

| Sorties | Genre |
|---|---|
| (résultat) | Action |
| Retiré | Un nombre |

---

## Lire une liste

![Lire une liste](images/fr/block-l_lit.png)

**Le nombre à cette place, combien il y en a, et si la liste contient le nombre cherché.**

Trois réponses à la fois : le nombre à cette **Place** (le premier est 1, et il sort 0 s'il n'y a rien), combien il y en a, et si le **Nombre cherché** est quelque part dans la liste. Calculé LED par LED, **Contient** peut dessiner toute une forme : c'est ainsi que [The Snake?!](Le-Snake.md) montre le serpent. *Depuis la 0.11.0.*

> Exemple : Allumer seulement les LED dont le numéro est dans la liste.

**Réglages sur le bloc**

- **Nom** : le nom de la liste

| Entrées | Genre | Sans fil |
|---|---|---|
| Place | Un nombre | 1 |
| Nombre cherché | Un nombre | 0 |

| Sorties | Genre |
|---|---|
| Nombre | Un nombre |
| Combien | Un nombre |
| Contient | Oui ou non |
