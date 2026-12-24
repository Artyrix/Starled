# Conditions : si, alors, sinon

[English](Conditions.md) · **Français**

*J'appuie sur ce bouton pendant que tel effet joue, alors fais autre chose.* C'est une condition. Elle peut porter sur trois choses, que tu peux combiner :

| Condition | Vraie tant que… |
|---|---|
| **Un bouton** | tu tiens ce bouton du joystick |
| **Un effet ou un blueprint** | il est en train de jouer, quoi qui l'ait lancé |
| **Un état du jeu** | il dure : en combat, posé, boucliers coupés… |

Aucune n'est obligatoire : un effet peut dépendre d'un autre effet seul, sans aucun bouton.

## La façon simple : dans un effet

![](images/fr/condition-menu.png)

1. Ouvre un effet. Sur la ligne **Seulement si**, clique sur **+ Condition**.
2. Choisis un bouton à apprendre, un effet, ou un état du jeu.
3. Ajoutes-en d'autres si besoin, jusqu'à quatre. **Toutes** doivent être vraies.
4. Clique sur une condition pour demander le **contraire**. Elle devient rouge.

![](images/fr/condition-effect.png)

Celui-ci se lit : *quand la coque est touchée, seulement si l'alerte missile joue et que je ne tiens pas le bouton 5*.

**Quand les conditions sont-elles regardées ?**

- Avec un **évènement**, à l'instant où il arrive. Relâcher le bouton ensuite ne coupe pas le flash.
- Avec un **état**, tout le temps. L'effet démarre quand tout est vrai et s'arrête dès que ce n'est plus le cas.

**Pour réagir à une condition seule**, mets **Quand** sur **Toujours** : l'effet joue dès que les conditions sont vraies.

## La façon complète : dans un blueprint

Un effet ne sait que jouer ou ne pas jouer. Pour un **sinon**, un délai ou un compteur, prends des blocs :

![](images/fr/condition-blueprint.png)

1. **Bouton du joystick** envoie l'action quand tu appuies.
2. **Effet en cours** répond à la question *est-ce qu'il joue ?*
3. **Si… sinon** envoie l'action vers **Vrai** ou **Faux**.
4. Chaque côté joue sa propre animation.

Remplace le premier bloc pour partir d'autre chose : **Évènement du jeu** pour un impact, ou la sortie **Commence** d'**Effet en cours** pour réagir à l'effet lui-même, sans aucun bouton.

### Conditions courantes

| Tu veux | Blocs |
|---|---|
| A **et** B | **Et** |
| A **ou** B | **Ou** |
| A **mais pas** B | **Non** sur B, puis **Et** |
| Bouclier sous 30 % | **Valeur du jeu** → **Comparer** |
| Prévenir une seule fois | la condition → **Condition qui bascule** |
| Jusqu'à 2 secondes après un effet | **Effet en cours** avec **Délai** à 2 |
| Tenu plus d'une seconde | **Tenu** → **Chronomètre** → **Comparer** |
