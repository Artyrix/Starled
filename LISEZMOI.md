# SolR-Telemetrie

Outil **non officiel** et gratuit : les LED des Thrustmaster SOL-R suivent l'état de ton vaisseau
dans Star Citizen, par la télémétrie officielle du jeu (lecture seule, aucune action en jeu).
Il lit coque, boucliers, alertes, mode et alimentation. Rien n'est enregistré ni envoyé ailleurs.
Contact (support, vie privée) : l'auteur du projet.

## Installation
    sudo cp udev/70-solr-led.rules /etc/udev/rules.d/
    sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=usb --attr-match=idVendor=044f
    builds/v0.1.1/solr-telemetrie-0.1.1 sticks
Phrase secrète : même valeur dans `~/.config/solr-telemetrie/phrase` et dans `LIVE/user.cfg`
(`server.game.telemetry.passphrase`), ou copiée depuis Options > Comms, FOIP, VR & Head Tracking.

## Couleurs (identiques sur les deux sticks)
| Zone | Sens |
|---|---|
| Logo + pouce | coque : vert, orange, rouge ; clignote sous 25 % |
| Anneau haut / bas / gauche / droite | bouclier avant / arrière / gauche / droit : bleu, orange, rouge, éteint |
| Boutons | mode : orange SCM, bleu NAV, violet furtif ; rose clignotant = missile |
| Flash blanc | bouclier touché |
| Flash rouge | coque touchée |

Les voyants D1/D2 clignotent à chaque changement de couleur : c'est le micrologiciel du stick.

Compilation : `./build.sh`. Protocole LED : gort818/solr-led, Sammmy1036/SOL-R-LED-Studio.
SDK : github.com/cig-oss/starcitizen-sdk (Star Citizen Developer Terms).
