<!-- docs/faire-guide.mjs -->
# Starled : Guide

**Français** · [English](guide.md) · [Deutsch](guide.de.md) · [Español](guide.es.md)

## Découvrir Starled

Starled lit ce que Star Citizen annonce sur ton vaisseau et choisit la couleur des 20 LED de chaque joystick. Il n'appuie jamais à ta place et rien ne sort de ton PC.

- **Effets** : Une règle simple : quand telle chose arrive, joue telle animation sur telles LED. Environ 70 sont prêts.
- **Blueprints** : Ta propre logique, avec des blocs reliés par des fils. Pour tout ce qu'un effet simple ne sait pas faire.
- **Presets** : Des ambiances toutes prêtes : tourne le sélecteur de la base pour passer de l'une à l'autre.
- **Animations** : Tes animations, peintes étape par étape, LED par LED.
- **Constructeurs** : Les couleurs de chaque marque de vaisseau. Elles changent seules quand tu changes de vaisseau.
- **Test** : Un faux vaisseau pour tout essayer sans lancer le jeu.
- **Joysticks** : L'état de tes joysticks, le retour à l'éclairage d'usine et le joystick unique.
- **Réglages** : La liaison avec le jeu, les boutons suivis, la luminosité, la langue et le journal.

Chaque modification s'applique tout de suite sur tes vrais joysticks et s'enregistre seule. « Annuler » revient en arrière.

## Ton premier effet

![](captures/guide-effect-fr.jpg)

Le but : un flash rouge sur l'anneau quand ta coque est touchée. Compte deux minutes.

1. Ouvre « Effets », puis clique sur « Nouvel effet » en bas de la liste. Donne-lui un nom.
2. « Quand » : choisis « Coque touchée ». Un évènement arrive une fois, un état dure tant qu'il est vrai.
3. « Animation » : choisis « Flash ».
4. « LED » : double-clique sur « Anneau » pour ne garder que lui. Un simple clic ajoute ou retire un groupe, et les huit boutons se choisissent un par un.
5. « Couleurs » : prends un rouge fixe. Une couleur du constructeur, elle, suivrait ton vaisseau.
6. Clique sur « Tester en continu » et bouge « Vitesse » et « Durée » : tes joysticks suivent aussitôt.
7. « Priorité » : si deux effets veulent la même LED, la plus haute passe devant.

Envie d'aller plus loin ? « Personnaliser » transforme l'animation en étapes que tu peux repeindre.

## Ton premier blueprint

![](captures/guide-blueprint-fr.jpg)

Le but : quand tu tires, le pouce du joystick droit bat du beige à l'orange.

1. Dans « Blueprints », ouvre « Mes blueprints ▾ », puis « Nouveau blueprint… » et « Vide ».
2. Clic droit sur le plan : ajoute « État du jeu » et choisis « Tir des armes ». Il est vrai tant que tu tires.
3. Ajoute « Allumer ». Dans « LED », double-clique sur « Dessus (pouce) ». Dans « Stick », choisis « Droite ».
4. Tire un fil de la prise rouge d'« État du jeu » jusqu'à « Actif ». Le pouce s'allume déjà quand tu tires.
5. Ajoute « Mélanger », avec un beige en A et un orange en B. Relie-le à la « Couleur » du bloc « Allumer ».
6. Ajoute « Onde », forme « Monte puis retombe », « Fois par seconde » à 10. Relie-la à « Dosage » : la couleur bat dix fois par seconde.
7. Clique sur « Tester en continu » pour le voir sans jouer. En jeu, apprends d'abord ta gâchette à Starled : « Réglages », ligne « Tir ».
8. Pour finir, ajoute « Variable », de 1 à 15, et branche-la sur « Fois par seconde » : son curseur règle la vitesse.

## Conditions : si, alors, sinon

Une condition limite ce qui se passe : « j'appuie sur ce bouton pendant qu'une alerte joue, alors fais autre chose ». Il y a deux façons de faire.

1. Dans un effet, ligne « Seulement si », clique sur « + Condition ».
2. Choisis un bouton tenu, un effet en train de jouer ou un état du jeu. Jusqu'à quatre conditions, toutes doivent être vraies.
3. Clique sur une condition pour demander le contraire : elle devient rouge et commence par « Pas ».
4. Pour réagir à un bouton seul, mets « Quand » sur « Toujours » et ajoute le bouton en condition.

Avec un évènement, les conditions comptent à l'instant où il arrive. Avec un état, elles comptent tout le temps.

Pour un « sinon », passe au blueprint : « Bouton du joystick » lance l'action, « Effet en cours » donne la condition, et « Si… sinon » choisit la suite.

## Axes, crans et presets

Tout ce qui bouge sur tes joysticks peut agir sur les LED : le manche, les curseurs, le chapeau, le sélecteur à crans et la molette.

1. Une ambiance par cran : dans « Presets », clique sur « Nouveau preset », puis sur « Apprendre » et tourne le sélecteur de la base.
2. Coche ce que ce preset allume et règle sa luminosité. Recommence pour les autres crans.
3. La molette, elle, fait un appui à chaque cran. Apprends-la en bas à gauche : elle passe au preset suivant ou précédent.
4. Dans un blueprint, « Axe du joystick » donne une position de 0 à 1. Relie-la à une opacité, une couleur ou une vitesse.
5. « Sélecteur à crans » relié à « Couleur dans une liste » donne une couleur par cran.
6. Pour la molette, ajoute deux blocs « Bouton du joystick » et relie-les à « Suivant » et « Précédent » d'« Avancer dans une liste ».

Au démarrage, Starled lit la position du sélecteur : le bon preset se met en place tout seul.

## Les fils et les gestes

Un blueprint se lit de gauche à droite : ce qui se passe, ce que tu en fais, puis les LED. Une prise ne se branche que sur une prise du même genre.

- **Action** : Blanc. Une impulsion, à un instant précis : « fais-le maintenant ».
- **Oui ou non** : Rouge. Vrai ou faux, à chaque instant.
- **Un nombre** : Vert. Souvent de 0 à 1 : 0 = vide ou éteint, 1 = plein.
- **Une couleur** : Jaune. Fixe, ou celle du constructeur de ton vaisseau.

Rouge et vert vont ensemble : vrai vaut 1, faux vaut 0, et un nombre au-dessus de 0,5 compte comme vrai. Une entrée sans fil garde la valeur écrite dans le bloc.

- **Relier** : Tire d'une prise à l'autre. Lâche dans le vide : Starled propose les blocs qui conviennent.
- **Couper un fil** : Alt + clic sur le fil.
- **Se déplacer** : Clic droit maintenu, ou espace. Molette pour zoomer, F pour tout voir.
- **Copier des blocs** : Entoure-les à la souris, puis Ctrl+C et Ctrl+V, ou Ctrl+D pour dupliquer.
- **Agrandir les joysticks** : Tire le bord gauche de leur volet. Double-clic dessus pour revenir à la taille de départ.

## Tous les blocs

**Évènements** : Évènement du jeu, État qui change, Condition qui bascule, Toutes les…, Au démarrage

### Évènement du jeu

Part une fois, à l'instant où le jeu signale l'évènement.

*Exemple : Un éclat blanc à chaque impact sur le bouclier.*

- **Entrées** : –
- **Sorties** : Action

### État qui change

Part quand un état du jeu commence, puis quand il finit.

*Exemple : Une animation quand le boost part, une autre quand il s'arrête.*

- **Entrées** : –
- **Sorties** : Commence (action), Finit (action)

### Condition qui bascule

Part à l'instant où la condition devient vraie, ou redevient fausse.

*Exemple : Prévenir une seule fois quand la coque passe sous 30 %.*

- **Entrées** : Condition (oui ou non)
- **Sorties** : Devient vraie (action), Devient fausse (action)

### Toutes les…

Part à intervalle régulier, tant que « Actif » est vrai.

*Exemple : Un éclat toutes les deux secondes tant qu'un missile approche.*

- **Entrées** : Actif (oui ou non), Secondes (un nombre)
- **Sorties** : Action

### Au démarrage

Part une fois, quand le blueprint se met en marche.

*Exemple : Donner sa valeur de départ à un compteur.*

- **Entrées** : –
- **Sorties** : Action

**Joystick** : Bouton du joystick, Axe du joystick, Chapeau, Sélecteur à crans

### Bouton du joystick

Clique sur Apprendre puis appuie sur le bouton voulu. L'outil le regarde, il n'appuie jamais à ta place.

*Exemple : Changer l'ambiance du cockpit avec un bouton libre du joystick.*

- **Entrées** : –
- **Sorties** : Appuyé (action), Relâché (action), Tenu (oui ou non)

### Axe du joystick

Manche, torsion, curseur… Clique sur Apprendre puis bouge-le. « Position » va de 0 à 1, « Depuis le centre » de −1 à 1.

*Exemple : Le curseur de la base règle la luminosité de l'anneau.*

- **Entrées** : Zone morte (un nombre)
- **Sorties** : Position (un nombre), Depuis le centre (un nombre)

### Chapeau

Le chapeau de droite de la poignée (40) : une action par direction, et une condition tant qu'elle est tenue. Celui de gauche (30) envoie des boutons : prends « Bouton du joystick ».

*Exemple : La lumière part du côté où tu pousses le chapeau.*

- **Entrées** : –
- **Sorties** : Haut (action), Droite (action), Bas (action), Gauche (action), Haut tenu (oui ou non), Droite tenue (oui ou non), Bas tenu (oui ou non), Gauche tenue (oui ou non)

### Sélecteur à crans

Le sélecteur de la base (boutons 20 à 23). Donne son cran, de 1 à 4, même s'il n'a pas bougé depuis le démarrage.

*Exemple : Une couleur d'anneau différente sur chaque cran.*

- **Entrées** : –
- **Sorties** : Change (action), Cran (un nombre)

**Jeu** : État du jeu, Effet en cours, Valeur du jeu, Mesure, Constructeur, Nom du vaisseau

### État du jeu

Vrai tant que l'état dure.

*Exemple : Allumer l'anneau tant que tu es aux commandes.*

- **Entrées** : –
- **Sorties** : Oui ou non

### Effet en cours

Vrai tant qu'un effet ou un autre blueprint joue. « Délai » le garde vrai quelques secondes après la fin.

*Exemple : Un bouton qui lance une explosion pendant une alerte missile, et un simple flash sinon.*

- **Entrées** : Délai (un nombre)
- **Sorties** : Commence (action), Finit (action), Oui ou non

### Valeur du jeu

De 0 à 1 : 1 = plein. « Connue » est faux si le vaisseau ne donne pas cette valeur.

*Exemple : Faire rougir l'anneau à mesure que le bouclier baisse.*

- **Entrées** : –
- **Sorties** : Un nombre, Connue (oui ou non)

### Mesure

Battements du cœur par seconde, ou coups par seconde estimés pour l'arme.

*Exemple : Faire battre une LED au rythme du cœur de ton personnage.*

- **Entrées** : –
- **Sorties** : Un nombre

### Constructeur

Vrai si le vaisseau vient de ce constructeur.

*Exemple : Un effet réservé aux vaisseaux Drake.*

- **Entrées** : –
- **Sorties** : Oui ou non

### Nom du vaisseau

Vrai si le nom du vaisseau contient ce texte, par exemple « gladius ».

*Exemple : Un effet qui ne se joue que dans ton Gladius.*

- **Entrées** : –
- **Sorties** : Oui ou non

**Logique** : Et, Ou, Non, Comparer, Choisir un nombre, Choisir une couleur

### Et

Vrai si tout est vrai.

*Exemple : Alerte seulement si tu es en vol et que le bouclier est bas.*

- **Entrées** : A (oui ou non), B (oui ou non), C (oui ou non)
- **Sorties** : Oui ou non

### Ou

Vrai si au moins un est vrai.

*Exemple : Le même rouge pour un missile ou une coque critique.*

- **Entrées** : A (oui ou non), B (oui ou non), C (oui ou non)
- **Sorties** : Oui ou non

### Non

Inverse la condition.

*Exemple : Éteindre un effet pendant le quantum.*

- **Entrées** : Oui ou non
- **Sorties** : Oui ou non

### Comparer

Compare deux nombres.

*Exemple : Savoir si le bouclier est sous 0,3.*

- **Entrées** : A (un nombre), B (un nombre)
- **Sorties** : Oui ou non

### Choisir un nombre

Donne A si la condition est vraie, sinon B.

*Exemple : Une onde rapide en combat, lente le reste du temps.*

- **Entrées** : Condition (oui ou non), Si vrai (un nombre), Sinon (un nombre)
- **Sorties** : Un nombre

### Choisir une couleur

Donne A si la condition est vraie, sinon B.

*Exemple : Rouge si un missile approche, sinon la couleur du vaisseau.*

- **Entrées** : Condition (oui ou non), Si vrai (une couleur), Sinon (une couleur)
- **Sorties** : Une couleur

**Déroulé** : Si… sinon, Séquence, Attendre, Répéter, Bascule, Pas plus souvent que, Au hasard, Changer une variable, Ajouter à une variable

### Si… sinon

Envoie l'action d'un côté ou de l'autre selon la condition.

*Exemple : Un impact : éclat orange si le bouclier tient, rouge sinon.*

- **Entrées** : Action, Condition (oui ou non)
- **Sorties** : Vrai (action), Faux (action)

### Séquence

Lance les sorties dans l'ordre, au même instant.

*Exemple : Un seul évènement qui lance un éclat et ajoute 1 à un compteur.*

- **Entrées** : Action
- **Sorties** : 1 (action), 2 (action), 3 (action), 4 (action)

### Attendre

Laisse passer du temps avant la suite. Une action reçue pendant l'attente est ignorée.

*Exemple : Allumer l'anneau une demi-seconde après le logo.*

- **Entrées** : Action, Secondes (un nombre)
- **Sorties** : Action

### Répéter

Lance « Chaque fois » plusieurs fois, puis « Fini ».

*Exemple : Trois éclats de suite quand un missile est tiré sur toi.*

- **Entrées** : Action, Fois (un nombre), Secondes entre (un nombre)
- **Sorties** : Chaque fois (action), Fini (action), Numéro (un nombre)

### Bascule

Une fois A, une fois B. « Sur A » retient la position.

*Exemple : Un même bouton allume puis éteint une ambiance.*

- **Entrées** : Action
- **Sorties** : A (action), B (action), Sur A (oui ou non)

### Pas plus souvent que

Laisse passer une action, puis bloque les suivantes le temps donné.

*Exemple : Éviter que dix impacts par seconde lancent dix animations.*

- **Entrées** : Action, Secondes (un nombre)
- **Sorties** : Action

### Au hasard

Part par A ou par B, au tirage.

*Exemple : Alterner deux éclats différents sans ordre prévisible.*

- **Entrées** : Action, Chance de A (un nombre)
- **Sorties** : A (action), B (action)

### Changer une variable

Garde un nombre en mémoire sous un nom.

*Exemple : Remettre un compteur d'impacts à zéro au décollage.*

- **Entrées** : Action, Valeur (un nombre)
- **Sorties** : Action

### Ajouter à une variable

Ajoute (ou retire, si négatif) puis reste entre les deux bornes.

*Exemple : Compter les impacts reçus, jusqu'à 5.*

- **Entrées** : Action, Ajouter (un nombre), Minimum (un nombre), Maximum (un nombre)
- **Sorties** : Action

**Listes** : Avancer dans une liste, Aiguiller, Nombre dans une liste, Couleur dans une liste, Ajouter à une liste, Retirer d'une liste, Lire une liste

### Avancer dans une liste

Pour une molette qui fait un appui à chaque cran : retient la place où tu en es, de 1 au nombre de places.

*Exemple : Faire défiler tes couleurs préférées avec la molette.*

- **Entrées** : Suivant (action), Précédent (action), Revenir à 1 (action), Nombre de places (un nombre)
- **Sorties** : Change (action), Place (un nombre)

### Aiguiller

Envoie l'action vers la sortie qui porte ce numéro.

*Exemple : Une animation différente pour chaque cran du sélecteur.*

- **Entrées** : Action, Place (un nombre)
- **Sorties** : 1 (action), 2 (action), 3 (action), 4 (action), 5 (action), 6 (action), 7 (action), 8 (action)

### Nombre dans une liste

Donne le nombre rangé à cette place.

*Exemple : Lent, moyen, rapide : une vitesse d'onde par cran.*

- **Entrées** : Place (un nombre), 1 (un nombre), 2 (un nombre), 3 (un nombre), 4 (un nombre), 5 (un nombre), 6 (un nombre), 7 (un nombre), 8 (un nombre)
- **Sorties** : Un nombre

### Couleur dans une liste

Donne la couleur rangée à cette place.

*Exemple : Bleu en croisière, rouge en combat, vert en minage.*

- **Entrées** : Place (un nombre), 1 (une couleur), 2 (une couleur), 3 (une couleur), 4 (une couleur), 5 (une couleur), 6 (une couleur), 7 (une couleur), 8 (une couleur)
- **Sorties** : Une couleur

### Ajouter à une liste

Range un nombre dans une liste qui grandit, jusqu'à 200 nombres.

*Exemple : Retenir les LED touchées l'une après l'autre.*

- **Entrées** : Action, Nombre (un nombre)
- **Sorties** : Action

### Retirer d'une liste

Enlève un nombre de la liste, ou la vide. « Retiré » garde le dernier nombre enlevé.

*Exemple : Oublier le plus ancien des cinq derniers impacts.*

- **Entrées** : Action
- **Sorties** : Action, Retiré (un nombre)

### Lire une liste

Le nombre à cette place, combien il y en a, et si la liste contient le nombre cherché.

*Exemple : Allumer seulement les LED dont le numéro est dans la liste.*

- **Entrées** : Place (un nombre), Nombre cherché (un nombre)
- **Sorties** : Nombre (un nombre), Combien (un nombre), Contient (oui ou non)

**Nombres** : Variable, Calcul, Fonction, Changer d'échelle, Adoucir

### Variable

Un nombre gardé en mémoire. Règle-le au curseur, ou branche un fil sur « Valeur » pour qu'il suive un résultat.

*Exemple : Un curseur qui règle la vitesse d'une onde, ou le compteur d'impacts affiché sur l'anneau.*

- **Entrées** : Valeur (un nombre)
- **Sorties** : Un nombre

### Calcul

Opération entre deux nombres.

*Exemple : Multiplier deux ondes pour un battement irrégulier.*

- **Entrées** : A (un nombre), B (un nombre)
- **Sorties** : Un nombre

### Fonction

Transforme un nombre.

*Exemple : Avec 1 − x, une LED s'allume quand la jauge se vide.*

- **Entrées** : Un nombre
- **Sorties** : Un nombre

### Changer d'échelle

Ramène un nombre d'une plage à une autre, sans en sortir.

*Exemple : Passer d'un bouclier de 0 à 1 à une vitesse de 5 à 0,4.*

- **Entrées** : Nombre (un nombre), De (un nombre), à (un nombre), Vers (un nombre), à (un nombre)
- **Sorties** : Un nombre

### Adoucir

Suit le nombre avec du retard, au lieu de sauter.

*Exemple : Une jauge qui glisse au lieu de sauter à chaque impact.*

- **Entrées** : Nombre (un nombre), Secondes (un nombre)
- **Sorties** : Un nombre

**Temps** : Onde, Vacillement, Chronomètre

### Onde

Va et vient entre 0 et 1. Le décalage permet de faire courir l'onde sur les LED.

*Exemple : Faire respirer une LED, ou courir une lumière sur l'anneau.*

- **Entrées** : Fois par seconde (un nombre), Décalage (un nombre)
- **Sorties** : Un nombre

### Vacillement

Nombre au hasard entre 0 et 1, qui change en douceur. Différent sur chaque LED si « Par LED » est coché.

*Exemple : Un feu de camp, ou un néon abîmé quand la coque est basse.*

- **Entrées** : Fois par seconde (un nombre)
- **Sorties** : Un nombre

### Chronomètre

Secondes écoulées depuis que la condition est vraie, sinon 0.

*Exemple : Une lumière qui monte peu à peu pendant que tu tires.*

- **Entrées** : Condition (oui ou non)
- **Sorties** : Un nombre

**Couleurs** : Couleur, Mélanger, Arc-en-ciel, Intensité

### Couleur

Couleur fixe, ou du constructeur du vaisseau.

*Exemple : Une même couleur envoyée à plusieurs blocs.*

- **Entrées** : –
- **Sorties** : Une couleur

### Mélanger

0 donne A, 1 donne B, entre les deux un mélange.

*Exemple : Passer du bleu au rouge selon le bouclier.*

- **Entrées** : A (une couleur), B (une couleur), Dosage (un nombre)
- **Sorties** : Une couleur

### Arc-en-ciel

Fabrique une couleur. La teinte fait le tour des couleurs de 0 à 1.

*Exemple : Avec la position de la LED, un arc-en-ciel sur l'anneau.*

- **Entrées** : Teinte (un nombre), Saturation (un nombre), Intensité (un nombre)
- **Sorties** : Une couleur

### Intensité

Assombrit une couleur : 1 = telle quelle, 0 = éteinte.

*Exemple : Garder la couleur du vaisseau, mais très tamisée.*

- **Entrées** : Couleur (une couleur), Intensité (un nombre)
- **Sorties** : Une couleur

**LED** : Position de la LED, Allumer, Animer, Jouer une fois

### Position de la LED

Où se trouve la LED en train d'être calculée : l'effet peut changer d'une LED à l'autre.

*Exemple : Reliée au décalage d'une onde, la lumière tourne autour de l'anneau.*

- **Entrées** : –
- **Sorties** : Autour de l'anneau (un nombre), Gauche → droite (un nombre), Avant → pilote (un nombre), Distance au manche (un nombre), Stick droit (oui ou non)

### Allumer

Colore les LED tant que « Actif » est vrai. Tout ce qui y arrive est calculé LED par LED.

*Exemple : Le dernier bloc de la plupart des blueprints : il pose ta couleur sur les LED choisies.*

- **Entrées** : Actif (oui ou non), Couleur (une couleur), Opacité (un nombre)
- **Sorties** : –

### Animer

Joue une animation tant que « Actif » est vrai.

*Exemple : Une rotation sur l'anneau tant que le quantum charge.*

- **Entrées** : Actif (oui ou non), Couleur 1 (une couleur), Couleur 2 (une couleur), Couleur 3 (une couleur), Vitesse (un nombre), Valeur suivie (un nombre), Opacité (un nombre)
- **Sorties** : –

### Jouer une fois

Lance une animation pendant la durée donnée, puis « Fini ».

*Exemple : Un flash bref à chaque impact, puis plus rien.*

- **Entrées** : Action, Arrêter (action), Secondes (un nombre), Couleur 1 (une couleur), Couleur 2 (une couleur), Couleur 3 (une couleur), Vitesse (un nombre), Valeur suivie (un nombre), Opacité (un nombre)
- **Sorties** : Fini (action), En cours (oui ou non)

**Divers** : Note

### Note

Un mot pour t'y retrouver. Sans effet.

*Exemple : Expliquer ton montage à ceux qui ouvriront ton fichier .led.*

## Les autres pages

- **Animations** : Choisis une base dans « Nouvelle animation… », prends une couleur et peins les LED. Chaque étape a sa durée ; « Fondu » passe en douceur à la suivante.
- **Constructeurs** : Clique sur une marque pour voir et changer ses couleurs. « Automatique, selon le vaisseau » suit celui que tu pilotes.
- **Test** : Monte à bord, mets en marche, puis déclenche ce que tu veux. « Jouer une scène complète » enchaîne tout, du décollage à l'explosion.
- **Joysticks** : « Remettre les joysticks d’usine » rend les LED à Thrustmaster, sans perdre tes réglages. « Joystick unique » (bêta, Linux) garde tes touches quand tu changes de port USB.
- **Réglages** : Colle la phrase secrète du jeu (Options, Comms, FOIP, VR), puis montre à Starled ta gâchette et ton bouton d'autodestruction avec « Apprendre ».

## Partager et dépanner

- **Partager un blueprint** : « Mes blueprints ▾ », puis « Partager » : tu obtiens un fichier .led. Pour en ouvrir un, « Importer », ou lâche-le sur le plan.
- **Les LED ne suivent pas le jeu** : Regarde l'état en haut de la fenêtre. Sans liaison, recopie la phrase secrète du jeu dans « Réglages ».
- **Un bloc ne fait rien** : Lance « Tester en continu » et regarde les valeurs sur les blocs. Choisis un bloc du jeu pour lui imposer une valeur.
- **Un effet reste caché** : Un autre a une priorité plus haute sur les mêmes LED. Monte la sienne, ou coche « Voir seulement ce blueprint » pour vérifier.
- **Starled a planté** : Il redémarre ce qui s'est arrêté et te dit quoi. « Copier le rapport », dans « Réglages », prépare un texte à envoyer avec ta question.
