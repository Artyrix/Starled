# Ton premier blueprint

[English](Your-first-blueprint.md) · **Français**

**Le but :** quand tu tires, le pouce du joystick droit bat du beige à l'orange.

Un blueprint est un petit programme fait de blocs. Il se lit de gauche à droite : **ce qui se passe → ce que tu en fais → les LED**.

### 1. Ouvrir un plan vide

Dans **Blueprints**, ouvre **Mes blueprints**, puis **Nouveau blueprint…** et **Vide**.

![](images/fr/blueprint-1.png)

### 2. Dire quand

Clic droit sur le plan et tape *état* : ajoute **État du jeu**, puis choisis **Tir des armes** dedans. Le bloc est vrai tant que tu tires.

![](images/fr/blueprint-2.png)

### 3. Dire où

Ajoute **Allumer**. Dans **LED**, double-clique sur **Dessus (pouce)**. Dans **Stick**, choisis **Droite**.

![](images/fr/blueprint-3.png)

### 4. Les relier

Tire un fil de la prise rouge d'**État du jeu** jusqu'à **Actif**. Le rouge va avec le rouge : c'est un oui/non. **Tu as déjà un script qui marche** : le pouce s'allume quand tu tires.

![](images/fr/blueprint-4.png)

### 5. Ajouter deux couleurs

Ajoute **Mélanger**. Mets un beige en A et un orange en B, puis relie-le à **Couleur** sur **Allumer**. Pour l'instant la couleur reste à mi-chemin, car **Dosage** vaut 0,5.

![](images/fr/blueprint-5.png)

### 6. La faire bouger

Ajoute **Onde**, choisis **Monte puis retombe** et écris 10 dans **Fois par seconde**. Relie-la à **Dosage** : le mélange passe du beige à l'orange dix fois par seconde.

![](images/fr/blueprint-6.png)

### 7. L'essayer

Clique sur **Tester en continu**. Les nombres bougent sur les blocs et les fils actifs s'allument : c'est la meilleure façon de comprendre ce que fait un script. Clique sur un bloc pour lire à quoi il sert.

![](images/fr/blueprint-7.png)

### 8. Ajouter un réglage

Ajoute **Variable**, mets ses extrémités à 1 et 15, et relie-la à **Fois par seconde**. Son curseur règle maintenant la vitesse, en direct.

![](images/fr/blueprint-8.png)

Pour que ça marche en jeu, apprends d'abord ta gâchette à Starled : **Réglages**, ligne **Tir**.

> **Bloqué ?** Dans l'application, l'onglet **Guide** ouvre l'exemple terminé en un clic.

## Trois habitudes utiles

- **Teste après chaque fil.** Tu vois tout de suite lequel a cassé quelque chose.
- **Pars des LED** si tu es perdu : quelle couleur reçoivent-elles, et d'où vient-elle ?
- **Écris une **Note****, pour toi ou pour ceux avec qui tu partages.

La suite : [Les fils et les gestes](Fils-et-gestes.md), [Conditions : si, alors, sinon](Conditions-si-alors.md), [Tous les blocs](Tous-les-blocs.md).
