# The Snake?!

[English](The-Snake.md) · **Français**

*Et si on jouait à Snake sur les joysticks ?*

![](images/snake.gif)

**C'est une preuve de concept.** Personne n'a besoin d'un Snake dans son cockpit. Mais si des blocs et des fils savent faire tourner un jeu entier, avec un plateau, des règles, un score et un game over, ils sauront faire l'éclairage que tu as en tête.

Starled ne contient rien de prévu pour ça. Pas de jeu caché, pas de code : tout est dans le blueprint. 166 blocs, dont 18 commentaires.

## Le récupérer

**[⬇ The-Snake-FR.led](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake-FR.led)** (clic droit, *Enregistrer la cible du lien sous…*) · [English version](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake.led)

1. Il faut Starled **0.11.0** ou plus récent : le serpent vit dans les nouveaux blocs de liste. Si [la dernière version](https://github.com/Artyrix/Starled/releases/latest) est encore la 0.10.0, elle arrive.
2. Dans Starled, ouvre **Blueprints** et lâche le fichier sur le plan.
3. Appuie sur le chapeau gauche de la poignée **droite**, celui marqué 30.

Pas de joystick ? Clique sur **Lancer** dans les blocs *Bouton du joystick* : le jeu tourne tout aussi bien sur le dessin.

## Jouer

| Chapeau gauche, poignée droite | |
|---|---|
| Appuyer | nouvelle partie |
| Gauche, droite | diriger |
| Haut, bas | changer de ligne |

Blanc : la tête. Vert : le corps. Rouge : la pomme. On sort à droite, on revient à gauche. Le serpent accélère en grandissant, et l'anneau devient doré quand tu bats ton record.

> Le jeu reçoit toujours ces boutons. Joue dans un menu ou au sol, et décoche le blueprint avant de voler : il couvre tes autres effets.

## Comment ça marche

![](images/fr/snake-idea.png)

**Le plateau.** Les deux bases côte à côte font 2 lignes de 14 cases, numérotées de 1 à 28. Avec deux lignes, il a fallu changer une règle : haut et bas changent de ligne, puis le serpent continue tout droit.

**Le serpent est une liste** de numéros de cases, la queue d'abord. Toute l'astuce est là :

| Ce qui arrive | Ce que fait le blueprint |
|---|---|
| Avancer | **Ajouter à une liste** met la case suivante à la fin, **Retirer d'une liste** enlève la première |
| Manger | ajouter, sans rien retirer : le serpent a une case de plus |
| Se cogner | **Lire une liste** dit que la case suivante est déjà dans la liste |

**L'horloge.** **Toutes les…** donne le rythme. **Changer d'échelle** transforme la longueur de la liste en pause, de 0,42 à 0,17 seconde.

**L'écran.** Les mêmes blocs sont recalculés pour chaque LED. **Position de la LED** lui dit quelle case elle est, puis elle se demande : suis-je la tête ? Dans la liste ? La pomme ? Chaque réponse choisit une couleur.

![](images/fr/snake-screen.png)

**Le dé.** Il n'y a pas de bloc « dé ». Alors la pomme prend **Vacillement**, une lumière qui tremble, la multiplie par un grand nombre et garde ce qu'il y a après la virgule.

Le blueprint lui-même raconte tout ça, section par section, dans ses notes. Ouvre-le et descends.

## Est-ce que ça tient ?

Avant de le publier, des robots ont joué 100 parties dans le vrai moteur : 9 120 pas, comparés un par un, LED par LED, à un Snake écrit à part. Pas une différence, et neuf plateaux remplis.

## À toi

Change les couleurs, la vitesse, les boutons. Puis essaie autre chose : un jeu de réflexes, un chronomètre, un score de dogfight. [Recettes](Recettes.md) est un départ plus doux, et un fichier `.led` se partage facilement.
