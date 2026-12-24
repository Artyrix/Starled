# Axes, crans et presets

[English](Axes-notches-presets.md) · **Français**

*Depuis Starled 0.11.0.*

Tout ce qui bouge sur tes joysticks peut agir sur les LED. Le jeu reçoit toujours tout : Starled ne fait qu'écouter.

## Une ambiance par cran

Un **preset** retient quels effets et quels blueprints sont allumés, et la luminosité. Combat, croisière, discret : tourne le sélecteur de la base et tout suit.

![](images/fr/presets.png)

1. Dans **Effets** et **Blueprints**, coche ce que tu veux voir.
2. Ouvre **Presets** et clique sur **Nouveau preset**. Il copie ce qui est allumé.
3. Donne-lui un nom, clique sur **Apprendre**, puis tourne le sélecteur sur le cran voulu.
4. Ajuste sa liste et sa luminosité à droite. Recommence pour les autres crans.

Au démarrage, Starled lit la position du sélecteur et applique le bon preset. Un effet créé plus tard n'est pas touché par les presets plus anciens, tant que tu ne l'y coches ou décoches pas.

## Avec la molette

La molette en bas à gauche de la base fait un appui à chaque cran. Dès que tu as deux presets, apprends-la à **Suivant** et **Précédent**, en bas de la liste : elle les parcourt dans l'ordre. N'importe quel autre bouton marche aussi.

## Quel numéro pour quoi

| Sur le joystick | Ce que voit Starled |
|---|---|
| Sélecteur de la base | boutons 20 à 23, dont un toujours enfoncé |
| Molette de la base | bouton 9 ou 10 à chaque cran, 11 quand on appuie |
| Curseur de la base | un axe |
| Manche, torsion | des axes |
| Chapeau gauche de la poignée (30) | des boutons : 30 appuyé, 31 gauche, 32 haut, 33 droite, 34 bas |
| Chapeau droit de la poignée (40) | le bloc **Chapeau** |

C'est la disposition pour droitier, d'après le manuel Thrustmaster. **Apprendre** t'évite d'avoir à chercher tout ça.

## Dans un blueprint

- **Axe du joystick** donne une position : luminosité, couleur, vitesse.
- **Sélecteur à crans** avec **Couleur dans une liste** : une couleur par cran.
- **Avancer dans une liste** pour la molette, qui n'a pas de position à elle.

Trois exemples font exactement ça dans [Recettes](Recettes.md).
