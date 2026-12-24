# Recettes

[English](Recipes.md) · **Français**

Ces blueprints sont fournis avec Starled. Ouvre-en un avec **Mes blueprints** puis **Nouveau blueprint…**, lance **Tester en continu**, et change des choses pour voir ce qui se passe.

## Éclat quand je tire

![Éclat quand je tire](images/fr/recipe-1.png)

**État du jeu** est vrai pendant que tu tires et ouvre **Allumer**. **Onde** va et vient dix fois par seconde et déplace **Mélanger** entre le beige et l'orange. Le curseur de **Variable** règle la vitesse. **À essayer :** relie **Mesure** (cadence de tir) à la place de la variable.

## Bouton pendant une alerte

![Bouton pendant une alerte](images/fr/recipe-2.png)

Le bouton lance l'action. **Si… sinon** demande à **Effet en cours** si l'alerte missile joue : si oui, une explosion bleue ; sinon, un simple flash. **À essayer :** choisis un autre effet, ou un de tes blueprints, dans **Effet en cours**. **D'abord :** apprends ton bouton au premier bloc.

## Bouclier qui faiblit

![Bouclier qui faiblit](images/fr/recipe-3.png)

La valeur du bouclier fait deux choses à la fois : elle choisit la couleur et, par **Changer d'échelle**, elle règle la vitesse de l'onde. Plus le bouclier est vide, plus l'anneau est rouge et rapide. **À essayer :** remplace le bouclier par la coque.

## Radar tournant

![Radar tournant](images/fr/recipe-4.png)

**Position de la LED** décale un peu l'onde pour chaque LED : l'éclat court autour de l'anneau au lieu de tout allumer d'un coup. **À essayer :** **Gauche → droite** à la place d'**Autour de l'anneau**.

## Compteur d'impacts

![Compteur d'impacts](images/fr/recipe-5.png)

Chaque impact ajoute à une variable, et les LED montrent le compte. Un bon exemple de mémoire : l'action écrit le nombre, la lumière le lit. **À essayer :** change **Maximum**.

## Missile : trois éclats puis gyrophare

![Missile : trois éclats puis gyrophare](images/fr/recipe-6.png)

Quand l'alerte commence, **Répéter** joue trois éclats ; le gyrophare reste ensuite allumé tant que le missile approche. **À essayer :** plus de tours, ou une pause plus courte.

## Interrupteur d'ambiance

![Interrupteur d'ambiance](images/fr/recipe-7.png)

Un bouton, deux positions : **Bascule** retient celle où tu es et garde l'ambiance allumée. **D'abord :** apprends ton bouton.

## Feu de camp

![Feu de camp](images/fr/recipe-8.png)

**Vacillement** donne à chaque LED son propre nombre au hasard, qui choisit sa couleur et sa force. **À essayer :** du bleu et du blanc pour un feu froid.

## Une couleur par cran

![Une couleur par cran](images/fr/recipe-9.png)

Le sélecteur donne un nombre de 1 à 4, et la liste en fait une couleur. Il n'en faut pas plus. **À essayer :** remplace **Couleur dans une liste** par **Nombre dans une liste** et pilote la vitesse d'une **Onde**.

## Curseur de luminosité

![Curseur de luminosité](images/fr/recipe-10.png)

La position du curseur va droit dans **Opacité** : il tamise la lumière à la main. **D'abord :** clique sur **Apprendre** dans le premier bloc et bouge le curseur. **À essayer :** relie-le au **Dosage** de **Mélanger** pour glisser d'une couleur à une autre.

## Molette de couleurs

![Molette de couleurs](images/fr/recipe-11.png)

La molette n'envoie que des appuis : **Avancer dans une liste** retient donc où tu en es. **À essayer :** décoche **Repartir au début**, ou change le nombre de places.

## Partager les tiens

**Mes blueprints** → **Partager** te donne un fichier `.led`. Envoie-le tel quel : l'autre l'ouvre avec **Importer**, ou le lâche sur le plan. Il ne contient que les blocs, rien sur toi ni sur ton PC.
