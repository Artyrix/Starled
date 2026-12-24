# Ton premier effet

[English](Your-first-effect.md) · **Français**

**Le but :** un flash rouge sur l'anneau quand ta coque est touchée.

Un effet tient en une phrase : *quand* ceci arrive, joue *cette animation* sur *ces LED*, avec *ces couleurs*.

### 1. Le créer

Ouvre **Effets**, choisis une catégorie, puis clique sur **Nouvel effet** sous la liste. Donne-lui un nom.

![](images/fr/effect-1.png)

### 2. Choisir quand

Dans **Quand**, choisis **Coque touchée**. Le menu a deux parties :

- Les **évènements** arrivent une fois : un impact, un décollage. L'effet joue pendant **Durée**, puis s'arrête.
- Les **états** durent : en quantum, train sorti. L'effet joue tant que c'est vrai.

![](images/fr/effect-2.png)

### 3. Choisir l'animation

Dans **Animation**, choisis **Flash**. Le formulaire s'adapte : une jauge demande quelle valeur suivre, une rotation demande une vitesse.

### 4. Choisir les LED

Double-clique sur **Anneau** : seul l'anneau reste choisi.

- **Un clic** sur un groupe l'ajoute ou le retire.
- **Un double-clic** ne garde que celui-là.
- **La rangée de huit numéros** choisit les boutons un par un.
- Tu peux aussi cliquer sur les LED du dessin.

![](images/fr/effect-3.png)

### 5. Choisir les couleurs

Clique sur une couleur. En haut, celles du **constructeur** : elles changent avec ton vaisseau. En dessous, les couleurs **fixes**. Prends un rouge fixe.

![](images/fr/effect-4.png)

### 6. L'essayer

Clique sur **Tester en continu** : l'effet tourne en boucle sur tes vrais joysticks, sans le jeu. Bouge **Vitesse** et **Durée** pendant qu'il joue.

![](images/fr/effect-5.png)

### 7. Régler la priorité

Si deux effets veulent la même LED, la **Priorité** la plus haute gagne. Garde les alertes au-dessus de 70 et les ambiances de fond sous 20.

## Aller plus loin

- Ajouter une condition, comme *seulement pendant que je tiens ce bouton* : [Conditions : si, alors, sinon](Conditions-si-alors.md).
- Repeindre l'animation toi-même : clique sur **Personnaliser**, puis vois [Animations](Animations-par-etapes.md).
- Quand un effet simple ne suffit plus : [Ton premier blueprint](Ton-premier-blueprint.md).
