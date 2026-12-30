<div align="center">

<img src="src/page/icone.svg" width="72" alt="">

# Starled

[English](README.md) · **Français**

**Les LED de tes Thrustmaster SOL-R, pilotées par ton vaisseau dans Star Citizen.**

Boucliers, coque, armes, quantum, alertes : les joysticks s'allument selon ce qui se passe en jeu,
aux couleurs du constructeur de ton vaisseau. Et avec les blueprints, tu écris tes propres effets.

![Un vol : montée à bord, allumage, missile, tir, impacts](docs/captures/flight.gif)

</div>

> Projet non officiel et indépendant, ni approuvé ni pris en charge par Roberts Space Industries ou
> Cloud Imperium Games. Il est gratuit et le restera.

## Ce qu'il fait

- **Environ soixante-dix effets prêts** : tir, impacts sur le bouclier et la coque, missile en approche,
  modes de vol, quantum, minage, autodestruction, à pied… Chacun s'essaie, se modifie ou se coupe.
- **Des blueprints** : des blocs à relier pour écrire tes conditions et tes effets.
- **Des conditions** : seulement si tu tiens un bouton, seulement pendant qu'un autre effet joue, seulement dans tel état du jeu, ou le contraire.
- **Des presets** : un ensemble d'effets par cran du sélecteur de la base, ou l'un après l'autre avec sa molette.
- **Des animations** dessinées étape par étape, LED par LED.
- **23 palettes de constructeurs** : l'éclairage et la mise en route suivent le vaisseau piloté.
- **Tout est en direct** : change une couleur, un fil ou une durée, les joysticks suivent aussitôt.
  *Tester en continu* fait tourner un effet, une animation ou un blueprint sans le jeu pendant que tu le modifies.
- **Une application** pour Linux et Windows : une icône dans la barre, un petit panneau qui dit si les joysticks et
  le jeu sont reliés, et une fenêtre pour tout régler.
- **Retour à l'éclairage d'usine** en un clic, et reprise quand tu veux.

L'interface existe en **français, anglais, allemand et espagnol** ; elle suit ton système et se change dans les réglages.
Les traductions sont dans [app/langues](app/langues) : corrections et nouvelles langues sont bienvenues.

## Pas de joystick ? Essaie quand même

Pas besoin d'un SOL-R, ni même du jeu, pour s'amuser avec Starled. Les deux sticks sont dessinés à l'écran, et leurs LED
s'y allument exactement comme le moteur les calcule.

- **Fais des blueprints** : relie des blocs, clique sur *Lancer* sur un évènement, et regarde les valeurs passer dans les fils.
- **Règle des effets et des animations** : change une couleur ou une durée, *Tester en continu* montre aussitôt le résultat.
- **Fais semblant de voler** : la page *Test* permet de choisir un vaisseau, de baisser ses boucliers ou de lancer un missile.
- **Joue à Snake** : [The Snake?!](https://github.com/Artyrix/Starled/wiki/Le-Snake) est un jeu entier fait de blocs, et il se lance à la souris.

Alors vas-y : installe-le, bidouille, et partage tes fichiers `.led` dans un [ticket](https://github.com/Artyrix/Starled/issues).
Quelqu'un qui a les joysticks sera ravi de les voir s'allumer.

## D'autres joysticks ?

Starled ne connaît que le Thrustmaster SOL-R pour l'instant, mais je ne suis pas fermé à l'idée de l'ouvrir à d'autres
joysticks et à d'autres périphériques. Ça se fera à la demande : s'il y en a, je verrai.

Le souci, c'est le matériel. Chaque appareil a sa façon de piloter ses LED, et sans l'avoir en main, c'est compliqué.
Si tu veux voir le tien pris en charge, [ouvre un ticket](https://github.com/Artyrix/Starled/issues) avec son nom exact,
et dis-moi si tu pourrais faire des essais dessus.

## Documentation

**[Ouvrir le wiki](https://github.com/Artyrix/Starled/wiki/Accueil)** : tout, étape par étape, avec une image à chaque fois.

| | |
|---|---|
| [Installer Starled](https://github.com/Artyrix/Starled/wiki/Installer-Starled) | l'installer, relier le jeu, lui apprendre ta gâchette |
| [Ton premier effet](https://github.com/Artyrix/Starled/wiki/Ton-premier-effet) | un flash rouge quand tu es touché, en deux minutes |
| [Ton premier blueprint](https://github.com/Artyrix/Starled/wiki/Ton-premier-blueprint) | un script qui réagit quand tu tires, en huit étapes |
| [Conditions](https://github.com/Artyrix/Starled/wiki/Conditions-si-alors) | si, alors, sinon : boutons, effets en train de jouer, états du jeu |
| [Axes, crans et presets](https://github.com/Artyrix/Starled/wiki/Axes-crans-presets) | manche, curseur, sélecteur, molette : les faire agir sur les LED |
| [Tous les blocs](https://github.com/Artyrix/Starled/wiki/Tous-les-blocs) | les 54 blocs, un par un : à quoi ils servent, comment, leurs prises |
| [Recettes](https://github.com/Artyrix/Starled/wiki/Recettes) | onze scripts qui marchent, expliqués |
| [Dépannage](https://github.com/Artyrix/Starled/wiki/Depannage) | quand quelque chose ne s'allume pas |
| [The Snake?!](https://github.com/Artyrix/Starled/wiki/Le-Snake) | un Snake jouable, fait uniquement de blocs, à télécharger |

Une version plus courte est dans l'application (onglet *Guide*) et [ici](docs/guide.fr.md).

## Blueprints

Un blueprint, ce sont des blocs reliés par des fils, comme dans Unreal Engine.

- Les **fils blancs** portent des actions : un évènement part, puis les blocs s'exécutent l'un après l'autre
  (si/sinon, attendre, répéter, bascule, hasard, variables…).
- Les **fils de couleur** portent des valeurs, recalculées à chaque image : oui/non, nombres, couleurs.
- Le bloc **Position de la LED** fait varier l'effet d'une LED à l'autre : vagues, radar, feu.
- Tout est **en direct** : les valeurs s'affichent sur les blocs, les fils actifs s'allument.
  Tu peux aussi lancer un évènement ou imposer une valeur à la main, sans le jeu.
- Les **variables ont un curseur**, et un fil peut les piloter pour qu'elles suivent un résultat.
- **Tes mains comptent aussi** : manche, curseur, chapeaux et sélecteur donnent des valeurs, et les listes choisissent parmi plusieurs.
- Onze exemples sont fournis, et un blueprint se partage en fichier `.led` : importe-le, ou lâche-le sur le plan.

**Tu débutes ? Va voir la documentation ci-dessus : elle part de zéro.**

**Le bouclier faiblit : l'anneau rougit et bat plus vite**

![Blueprint du bouclier en marche](docs/captures/blueprint-shield.gif)

**Missile : trois éclats, puis un gyrophare**

![Blueprint du missile en marche](docs/captures/blueprint-missile.gif)

**Feu de camp : chaque LED vacille à sa façon**

![Blueprint du feu de camp en marche](docs/captures/blueprint-fire.gif)

| Gestes | |
|---|---|
| Clic droit | ajouter un bloc |
| Tirer un fil dans le vide | ajouter un bloc qui s'y branche |
| Clic droit maintenu, ou Espace + glisser | se déplacer |
| Molette | zoom |
| Alt + clic sur un fil ou une prise | couper |
| Suppr, Ctrl+C / V / D, Ctrl+Z, F | effacer, copier / coller / dupliquer, annuler, tout voir |

## Ce qu'il ne fait pas

- Il **n'agit jamais dans le jeu** de lui-même. Le joystick unique (bêta) ne transmet que tes gestes ; la télémétrie n'y entre jamais.
- **Rien ne sort de ton PC.** Ni compte, ni serveur, ni statistiques. La page ne répond que sur `127.0.0.1`.
- Il ne touche ni aux fichiers du jeu, ni à sa mémoire, ni à l'anti-triche. Il lit la télémétrie officielle
  (SDK de Star Citizen), l'état des deux joysticks, et `Game.log` pour savoir quand un vaisseau est détruit.

## Joystick unique (bêta, Linux)

Star Citizen perd parfois les joysticks ou les mélange quand ils changent de port USB. Starled peut les réunir en un seul
joystick virtuel, toujours le même, quel que soit le port des vrais. Il recopie tes gestes, un pour un.

- Il faut réassigner tes commandes une fois, sur `Starled Virtual Joystick`.
- Un périphérique de jeu a 8 axes au plus : tu choisis lesquels, page *Joysticks*.
- Pendant ce temps, les vrais joysticks sont en sourdine pour le jeu. Éteins-le, ou quitte Starled, et ils reviennent.
- Il est éteint par défaut et **n'a pas encore été essayé en jeu**.

## Installation

Pour éclairer tes joysticks en jeu, il faut une ou deux bases SOL-R ([sans, tu peux quand même essayer](#pas-de-joystick--essaie-quand-même)), Star Citizen 5.0 ou plus récent avec la télémétrie activée, et Linux (x86-64) ou
Windows 10/11 (64 bits).

**[Télécharger la dernière version](https://github.com/Artyrix/Starled/releases/latest)**, pour Linux ou Windows.

**Linux** : ouvre `Starled-<version>-x86_64.AppImage`. Elle se copie dans `~/.local/share/starled`, s'ajoute au menu et au
bureau, et démarre avec la session. Si le panneau dit que les LED sont à autoriser, clique sur *Autoriser* : le système
demande ton mot de passe une fois, pour ajouter une règle udev. `--desinstaller` retire tout.

**Windows** : branche les joysticks et ouvre `Starled-Setup-<version>.exe`. L’installateur associe le pilote
WinUSB de Microsoft à l’interface des LED (MI_01). Il laisse les commandes du joystick (MI_00) intactes.
La désinstallation retire WinUSB. SmartScreen peut afficher un avertissement car l’installateur n’est pas signé.

Si les LED restent inaccessibles, le service Thrustmaster Hotas (`tmHInstall`) peut avoir remis le pilote
`tmhbulk` en quelques secondes. Pour réessayer, arrête temporairement ce service dans `services.msc`, puis
clique sur *Autoriser* dans Starled. Starled ne modifie pas le service. Si Windows attend un redémarrage,
redémarre le PC. Rebrancher les sticks ne suffit pas dans ce cas. Le journal est dans `%TEMP%\starled-pilote.log`.

Colle ensuite la phrase secrète affichée dans le jeu (Options > Comms, FOIP, VR) dans *Réglages*.

**Mises à jour** : Starled cherche une nouvelle version sur GitHub toutes les six heures et la propose ; rien ne s'installe
avant que tu cliques sur *Mettre à jour*. Il télécharge alors le fichier, vérifie son empreinte SHA-256, se remplace et
redémarre, avec tes réglages. Windows demande ton accord. Aucune notification pendant une partie, et la recherche se coupe
dans le menu de l'icône (*Chercher toute seule*). À part cette demande à GitHub, Starled n'envoie rien.

Pour compiler (`./build.sh`, les deux versions vont dans `builds/v<version>/`), sous Linux : Rust, Node.js, `curl`, `unzip`, et pour la version Windows `mingw64-gcc`, Wine, `xvfb-run` et
`rustup target add x86_64-pc-windows-gnu`.

Le moteur marche aussi seul, avec sa page dans le navigateur : `starled-<version> ouvrir` (ou `test`, `demo`, `sticks`, `autoriser`).

## Tes données

Tout est dans `~/.config/starled` (`%APPDATA%\starled` sous Windows) : tes réglages (`effets.json`) et la phrase secrète (`phrase`).
La télémétrie sert sur le moment et n'est jamais enregistrée. Supprime le dossier pour tout effacer.
Un journal des démarrages et des erreurs reste sur ton PC, sans ton dossier personnel ni ton nom d'utilisateur : *Réglages → Voir le journal*.
Si quelque chose plante, Starled le relance et te le dit ; *Copier le rapport* prépare un texte à coller dans un ticket.
Question, bug ou vie privée : [ouvre un ticket](https://github.com/Artyrix/Starled/issues), sans y mettre ta phrase secrète.

## Limites connues

- Les LED ont été vérifiées sur de vrais joysticks, et la télémétrie avec le faux serveur du SDK.
  Les essais dans le vrai jeu ne font que commencer : tes retours sont bienvenus.
- La télémétrie n'annonce pas les tirs : ils sont déduits de la gâchette quand une arme est prête,
  et la cadence est estimée d'après le nom de l'arme.
- L'autodestruction est déduite du bouton de joystick que tu lui apprends ; le clavier n'est pas lu.
- Le retour à l'éclairage d'usine redémarre les joysticks par l'USB. Aucune commande officielle n'est connue : si des couleurs restent, débranche-les une fois.
- Sous Windows, la lecture des axes, du chapeau et du sélecteur n'a pas encore été essayée sur un vrai PC.
- Les voyants D1/D2 clignotent à chaque changement : c'est le micrologiciel du joystick.

## Licence

Le code de Starled est sous [licence MIT](LICENSE). Il utilise le
[SDK de Star Citizen](https://github.com/cig-oss/starcitizen-sdk), téléchargé par Cargo et non inclus ici, dont les
conditions n'autorisent qu'un **usage gratuit et non commercial** ; elles valent aussi pour toute version compilée que tu partages.
Protocole des LED : merci à [gort818/solr-led](https://github.com/gort818/solr-led) et à Sammmy1036/SOL-R-LED-Studio.
Police [Electrolize](https://fonts.google.com/specimen/Electrolize) de Cyreal, sous [SIL Open Font License](src/page/OFL.txt).
