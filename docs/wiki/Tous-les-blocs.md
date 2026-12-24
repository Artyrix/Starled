# Tous les blocs

[English](Blocks.md) · **Français**

Les 54 blocs, par famille. Chaque page montre le bloc, à quoi il sert, comment il marche, et toutes ses prises.

### [Évènements](Blocs-Evenements.md)

Là où commencent les scripts. Ils envoient des **actions** (fils blancs) quand quelque chose arrive. Leur bouton *Lancer* permet de les faire partir à la main.

| Bloc | Ce qu'il fait |
|---|---|
| [Évènement du jeu](Blocs-Evenements.md#évènement-du-jeu) | Part une fois, à l'instant où le jeu signale l'évènement. |
| [État qui change](Blocs-Evenements.md#état-qui-change) | Part quand un état du jeu commence, puis quand il finit. |
| [Condition qui bascule](Blocs-Evenements.md#condition-qui-bascule) | Part à l'instant où la condition devient vraie, ou redevient fausse. |
| [Toutes les…](Blocs-Evenements.md#toutes-les) | Part à intervalle régulier, tant que « Actif » est vrai. |
| [Au démarrage](Blocs-Evenements.md#au-démarrage) | Part une fois, quand le blueprint se met en marche. |

### [Joystick](Blocs-Joystick.md)

Ce que font tes mains : boutons, manche, curseurs, chapeau, sélecteur à crans. Starled ne fait qu'écouter, le jeu reçoit toujours tout.

| Bloc | Ce qu'il fait |
|---|---|
| [Bouton du joystick](Blocs-Joystick.md#bouton-du-joystick) | Clique sur Apprendre puis appuie sur le bouton voulu. L'outil le regarde, il n'appuie jamais à ta place. |
| [Axe du joystick](Blocs-Joystick.md#axe-du-joystick) | Manche, torsion, curseur… Clique sur Apprendre puis bouge-le. « Position » va de 0 à 1, « Depuis le centre » de −1 à 1. |
| [Chapeau](Blocs-Joystick.md#chapeau) | Le chapeau de droite de la poignée (40) : une action par direction, et une condition tant qu'elle est tenue. Celui de gauche (30) envoie des boutons : prends « Bouton du joystick ». |
| [Sélecteur à crans](Blocs-Joystick.md#sélecteur-à-crans) | Le sélecteur de la base (boutons 20 à 23). Donne son cran, de 1 à 4, même s'il n'a pas bougé depuis le démarrage. |

### [Jeu](Blocs-Jeu.md)

Ce que dit le jeu en ce moment. Choisis-en un pendant un test pour lui imposer une valeur.

| Bloc | Ce qu'il fait |
|---|---|
| [État du jeu](Blocs-Jeu.md#état-du-jeu) | Vrai tant que l'état dure. |
| [Effet en cours](Blocs-Jeu.md#effet-en-cours) | Vrai tant qu'un effet ou un autre blueprint joue. « Délai » le garde vrai quelques secondes après la fin. |
| [Valeur du jeu](Blocs-Jeu.md#valeur-du-jeu) | De 0 à 1 : 1 = plein. « Connue » est faux si le vaisseau ne donne pas cette valeur. |
| [Mesure](Blocs-Jeu.md#mesure) | Battements du cœur par seconde, ou coups par seconde estimés pour l'arme. |
| [Constructeur](Blocs-Jeu.md#constructeur) | Vrai si le vaisseau vient de ce constructeur. |
| [Nom du vaisseau](Blocs-Jeu.md#nom-du-vaisseau) | Vrai si le nom du vaisseau contient ce texte, par exemple « gladius ». |

### [Logique](Blocs-Logique.md)

Pour combiner des conditions et choisir entre deux valeurs.

| Bloc | Ce qu'il fait |
|---|---|
| [Et](Blocs-Logique.md#et) | Vrai si tout est vrai. |
| [Ou](Blocs-Logique.md#ou) | Vrai si au moins un est vrai. |
| [Non](Blocs-Logique.md#non) | Inverse la condition. |
| [Comparer](Blocs-Logique.md#comparer) | Compare deux nombres. |
| [Choisir un nombre](Blocs-Logique.md#choisir-un-nombre) | Donne A si la condition est vraie, sinon B. |
| [Choisir une couleur](Blocs-Logique.md#choisir-une-couleur) | Donne A si la condition est vraie, sinon B. |

### [Déroulé](Blocs-Deroule.md)

Pour guider les actions : choisir, attendre, répéter, compter.

| Bloc | Ce qu'il fait |
|---|---|
| [Si… sinon](Blocs-Deroule.md#si-sinon) | Envoie l'action d'un côté ou de l'autre selon la condition. |
| [Séquence](Blocs-Deroule.md#séquence) | Lance les sorties dans l'ordre, au même instant. |
| [Attendre](Blocs-Deroule.md#attendre) | Laisse passer du temps avant la suite. Une action reçue pendant l'attente est ignorée. |
| [Répéter](Blocs-Deroule.md#répéter) | Lance « Chaque fois » plusieurs fois, puis « Fini ». |
| [Bascule](Blocs-Deroule.md#bascule) | Une fois A, une fois B. « Sur A » retient la position. |
| [Pas plus souvent que](Blocs-Deroule.md#pas-plus-souvent-que) | Laisse passer une action, puis bloque les suivantes le temps donné. |
| [Au hasard](Blocs-Deroule.md#au-hasard) | Part par A ou par B, au tirage. |
| [Changer une variable](Blocs-Deroule.md#changer-une-variable) | Garde un nombre en mémoire sous un nom. |
| [Ajouter à une variable](Blocs-Deroule.md#ajouter-à-une-variable) | Ajoute (ou retire, si négatif) puis reste entre les deux bornes. |

### [Listes](Blocs-Listes.md)

Pour choisir entre plusieurs valeurs, ou en retenir toute une série. Les places se comptent à partir de 1.

| Bloc | Ce qu'il fait |
|---|---|
| [Avancer dans une liste](Blocs-Listes.md#avancer-dans-une-liste) | Pour une molette qui fait un appui à chaque cran : retient la place où tu en es, de 1 au nombre de places. |
| [Aiguiller](Blocs-Listes.md#aiguiller) | Envoie l'action vers la sortie qui porte ce numéro. |
| [Nombre dans une liste](Blocs-Listes.md#nombre-dans-une-liste) | Donne le nombre rangé à cette place. |
| [Couleur dans une liste](Blocs-Listes.md#couleur-dans-une-liste) | Donne la couleur rangée à cette place. |
| [Ajouter à une liste](Blocs-Listes.md#ajouter-à-une-liste) | Range un nombre dans une liste qui grandit, jusqu'à 200 nombres. |
| [Retirer d'une liste](Blocs-Listes.md#retirer-dune-liste) | Enlève un nombre de la liste, ou la vide. « Retiré » garde le dernier nombre enlevé. |
| [Lire une liste](Blocs-Listes.md#lire-une-liste) | Le nombre à cette place, combien il y en a, et si la liste contient le nombre cherché. |

### [Nombres](Blocs-Nombres.md)

Pour transformer des valeurs avant de les envoyer à une couleur ou une vitesse.

| Bloc | Ce qu'il fait |
|---|---|
| [Variable](Blocs-Nombres.md#variable) | Un nombre gardé en mémoire. Règle-le au curseur, ou branche un fil sur « Valeur » pour qu'il suive un résultat. |
| [Calcul](Blocs-Nombres.md#calcul) | Opération entre deux nombres. |
| [Fonction](Blocs-Nombres.md#fonction) | Transforme un nombre. |
| [Changer d'échelle](Blocs-Nombres.md#changer-déchelle) | Ramène un nombre d'une plage à une autre, sans en sortir. |
| [Adoucir](Blocs-Nombres.md#adoucir) | Suit le nombre avec du retard, au lieu de sauter. |

### [Temps](Blocs-Temps.md)

Ce qui bouge tout seul : c'est de là que vient l'animation.

| Bloc | Ce qu'il fait |
|---|---|
| [Onde](Blocs-Temps.md#onde) | Va et vient entre 0 et 1. Le décalage permet de faire courir l'onde sur les LED. |
| [Vacillement](Blocs-Temps.md#vacillement) | Nombre au hasard entre 0 et 1, qui change en douceur. Différent sur chaque LED si « Par LED » est coché. |
| [Chronomètre](Blocs-Temps.md#chronomètre) | Secondes écoulées depuis que la condition est vraie, sinon 0. |

### [Couleurs](Blocs-Couleurs.md)

Pour fabriquer une couleur. Tout ce qui est ici va vers l'entrée jaune d'un bloc LED.

| Bloc | Ce qu'il fait |
|---|---|
| [Couleur](Blocs-Couleurs.md#couleur) | Couleur fixe, ou du constructeur du vaisseau. |
| [Mélanger](Blocs-Couleurs.md#mélanger) | 0 donne A, 1 donne B, entre les deux un mélange. |
| [Arc-en-ciel](Blocs-Couleurs.md#arc-en-ciel) | Fabrique une couleur. La teinte fait le tour des couleurs de 0 à 1. |
| [Intensité](Blocs-Couleurs.md#intensité) | Assombrit une couleur : 1 = telle quelle, 0 = éteinte. |

### [LED](Blocs-LED.md)

Là où finissent les scripts : ce que montrent vraiment les joysticks.

| Bloc | Ce qu'il fait |
|---|---|
| [Position de la LED](Blocs-LED.md#position-de-la-led) | Où se trouve la LED en train d'être calculée : l'effet peut changer d'une LED à l'autre. |
| [Allumer](Blocs-LED.md#allumer) | Colore les LED tant que « Actif » est vrai. Tout ce qui y arrive est calculé LED par LED. |
| [Animer](Blocs-LED.md#animer) | Joue une animation tant que « Actif » est vrai. |
| [Jouer une fois](Blocs-LED.md#jouer-une-fois) | Lance une animation pendant la durée donnée, puis « Fini ». |

### [Divers](Blocs-Divers.md)

Le reste.

| Bloc | Ce qu'il fait |
|---|---|
| [Note](Blocs-Divers.md#note) | Un mot pour t'y retrouver. Sans effet. |


**Lire les tableaux.** *Sans fil* est la valeur utilisée quand rien n'est relié ; tu peux la changer directement sur le bloc. Les genres sont expliqués dans [Les fils et les gestes](Fils-et-gestes.md).
