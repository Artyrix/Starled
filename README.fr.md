<div align="center">

<img src="src/page/icone.svg" width="72" alt="">

# Starled

[English](README.md) · **Français**

**Les LED de tes Thrustmaster SOL-R, pilotées par ton vaisseau dans Star Citizen.**

Boucliers, coque, armes, quantum, alertes : les joysticks s'allument selon ce qui se passe en jeu,
aux couleurs du constructeur de ton vaisseau. Et avec les blueprints, tu écris tes propres effets.

![L'éditeur de blueprints](docs/captures/blueprints.png)

</div>

> Projet non officiel et indépendant, ni approuvé ni pris en charge par Roberts Space Industries ou
> Cloud Imperium Games. Il est gratuit et le restera.

## Ce qu'il fait

- **Environ soixante-dix effets prêts** : tir, impacts sur le bouclier et la coque, missile en approche,
  modes de vol, quantum, minage, autodestruction, à pied… Chacun s'essaie, se modifie ou se coupe.
- **Des blueprints** : des blocs à relier pour écrire tes conditions et tes effets.
- **Des animations** dessinées étape par étape, LED par LED.
- **23 palettes de constructeurs** : l'éclairage et la mise en route suivent le vaisseau piloté.
- **Une page de test** : un vaisseau simulé, pour voir chaque effet sur les vrais joysticks sans lancer le jeu.

## Blueprints

Un blueprint, ce sont des blocs reliés par des fils, comme dans Unreal Engine.

- Les **fils blancs** portent des actions : un évènement part, puis les blocs s'exécutent l'un après l'autre
  (si/sinon, attendre, répéter, bascule, hasard, variables…).
- Les **fils de couleur** portent des valeurs, recalculées à chaque image : oui/non, nombres, couleurs.
- Le bloc **Position de la LED** fait varier l'effet d'une LED à l'autre : vagues, radar, feu.
- Tout est **en direct** : les valeurs s'affichent sur les blocs, les fils actifs s'allument.
  Tu peux aussi lancer un évènement ou imposer une valeur à la main, sans le jeu.
- Six exemples sont fournis, et un blueprint s'enregistre dans un fichier pour être partagé.

| Gestes | |
|---|---|
| Clic droit | ajouter un bloc |
| Tirer un fil dans le vide | ajouter un bloc qui s'y branche |
| Clic droit maintenu, ou Espace + glisser | se déplacer |
| Molette | zoom |
| Alt + clic sur un fil ou une prise | couper |
| Suppr, Ctrl+C / V / D, Ctrl+Z, F | effacer, copier / coller / dupliquer, annuler, tout voir |

## Ce qu'il ne fait pas

- Il **n'agit jamais dans le jeu**. Il regarde les boutons du joystick, il n'appuie jamais dessus.
- **Rien ne sort de ton PC.** Ni compte, ni serveur, ni statistiques. La page ne répond que sur `127.0.0.1`.
- Il ne touche ni aux fichiers du jeu, ni à sa mémoire, ni à l'anti-triche. Il lit la télémétrie officielle
  (SDK de Star Citizen), l'état des deux joysticks, et `Game.log` pour savoir quand un vaisseau est détruit.

## Installation

Il faut Linux (x86-64), une ou deux bases SOL-R, Star Citizen 5.0 ou plus récent avec la télémétrie activée,
et pour compiler : Rust, `curl` et `unzip`.

```sh
git clone https://github.com/Artyrix/Starled.git
cd Starled
./build.sh                       # lance les tests, puis écrit builds/v<version>/

sudo cp udev/70-solr-led.rules /etc/udev/rules.d/
sudo udevadm control --reload    # puis rebranche les joysticks
```

Donne ensuite à Starled la phrase secrète affichée dans le jeu (Options > Comms, FOIP, VR) :

```sh
mkdir -p ~/.config/starled
nano ~/.config/starled/phrase    # colle la phrase, enregistre
chmod 600 ~/.config/starled/phrase
```

## Utilisation

```sh
./builds/v0.6.0/starled-0.6.0 ouvrir
```

`ouvrir` suit le jeu et ouvre la page http://127.0.0.1:8490 ; `test` ouvre la page de test ; `demo` joue tous les effets ;
`sticks` vérifie l'accès aux joysticks. Fermer la page laisse l'outil tourner, le bouton « Arrêter l'outil » l'éteint.
Si le jeu n'est pas trouvé, indique son dossier `LIVE` dans Réglages.

## Tes données

Tout est dans `~/.config/starled` : tes réglages (`effets.json`) et la phrase secrète (`phrase`).
La télémétrie sert sur le moment et n'est jamais enregistrée. Supprime le dossier pour tout effacer.
Question, bug ou vie privée : [ouvre un ticket](https://github.com/Artyrix/Starled/issues), sans y mettre ta phrase secrète.

## Limites connues

- Les LED ont été vérifiées sur de vrais joysticks, et la télémétrie avec le faux serveur du SDK.
  Les essais dans le vrai jeu ne font que commencer : tes retours sont bienvenus.
- La télémétrie n'annonce pas les tirs : ils sont déduits de la gâchette quand une arme est prête,
  et la cadence est estimée d'après le nom de l'arme.
- L'autodestruction est déduite du bouton de joystick que tu lui apprends ; le clavier n'est pas lu.
- Les voyants D1/D2 clignotent à chaque changement : c'est le micrologiciel du joystick.

## Licence

Le code de Starled est sous [licence MIT](LICENSE). Il utilise le
[SDK de Star Citizen](https://github.com/cig-oss/starcitizen-sdk), téléchargé par Cargo et non inclus ici, dont les
conditions n'autorisent qu'un **usage gratuit et non commercial** ; elles valent aussi pour toute version compilée que tu partages.
Protocole des LED : merci à [gort818/solr-led](https://github.com/gort818/solr-led) et à Sammmy1036/SOL-R-LED-Studio.
Police [Electrolize](https://fonts.google.com/specimen/Electrolize) de Cyreal, sous [SIL Open Font License](src/page/OFL.txt).
