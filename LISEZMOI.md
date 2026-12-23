# SolR-Telemetrie

Outil **non officiel** et gratuit : les LED des Thrustmaster SOL-R réagissent à ce qui se passe dans
Star Citizen. Il lit la télémétrie officielle, les boutons des deux joysticks et `Game.log`.
Il n'agit jamais dans le jeu, et rien ne sort de ce PC. Contact (support, vie privée) : l'auteur du projet.

## Utilisation
Raccourci « LED SOL-R (Star Citizen) », ou `solr-telemetrie ouvrir` : page http://127.0.0.1:8490.
Page de test : raccourci « Test LED SOL-R » ou onglet Test (jeu simulé, vraies LED).
Fermer la page laisse l'outil tourner ; le bouton Arrêter l'éteint.

Onglet Animations : on peint les LED étape par étape (durée, passage net ou fondu, boucle) ; « Personnaliser »
transforme un effet d'origine en étapes modifiables. Chaque effet peut viser des LED une par une.
Constructeurs : 23 palettes (`src/palettes.json`), écrans et lampes de cockpit relevés dans les fichiers de Star Citizen 5.0 ;
les aliens sont séparés (Aopoa, Gatac, Banu, Vanduul, Tevarin). Chaque marque a sa signature animée. Palette choisie selon
le vaisseau. Une couleur `@base`, `@accent1`, `@vif:30`… suit le constructeur ; `#rrggbb` reste fixe.
Réglages : boutons, luminosité, teintes, export et import. `SOLR_JOURNAL=1` note chaque changement d'état.

Un effet = **quand** (état ou évènement) + **animation** + **zones** + **couleurs** + vitesse, durée,
priorité. L'effet le plus prioritaire passe devant. Réglages : `~/.config/solr-telemetrie/effets.json`.

## Limites
- Tir : déduit de la gâchette, si une arme est prête. La cadence est estimée d'après le nom de l'arme.
- Autodestruction : déduite du bouton de joystick appris (le clavier n'est pas lu). Explosion : `Game.log`.
- Minage : le jeu ne donne ni la charge de la roche ni sa rupture.
- Les voyants D1/D2 clignotent à chaque changement : c'est le micrologiciel du stick.

## Installation
    sudo cp udev/70-solr-led.rules /etc/udev/rules.d/ && sudo udevadm control --reload
Puis rebrancher les sticks. Phrase secrète : même valeur dans `~/.config/solr-telemetrie/phrase` et
`LIVE/user.cfg` (`server.game.telemetry.passphrase`), ou copiée depuis Options > Comms, FOIP, VR.

Compilation : `./build.sh`. Protocole LED : gort818/solr-led, Sammmy1036/SOL-R-LED-Studio.
SDK : github.com/cig-oss/starcitizen-sdk (Star Citizen Developer Terms).
