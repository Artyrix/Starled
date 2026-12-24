# Installer Starled

[English](Installation.md) · **Français**

Il te faut une ou deux bases Thrustmaster SOL-R, Star Citizen 5.0 ou plus récent, et Linux (x86-64) ou Windows 10/11.

## 1. Installer Starled

Télécharge la [dernière version](https://github.com/Artyrix/Starled/releases/latest).

**Sous Linux**

1. Prends `Starled-<version>-x86_64.AppImage`.
2. Autorise-le à s'exécuter : clic droit sur le fichier, *Propriétés*, *Autoriser l'exécution*. Ou dans un terminal : `chmod +x Starled-*.AppImage`.
3. Ouvre-le. Il s'installe dans ton menu et sur le bureau, et démarre avec ta session.
4. Si le panneau dit que les LED doivent être autorisées, clique sur *Autoriser*. Ton système demande ton mot de passe une fois.

**Sous Windows**

1. Branche les joysticks.
2. Ouvre `Starled-Setup-<version>.exe`. Il n'est pas signé, SmartScreen peut donc t'avertir : *Informations complémentaires*, puis *Exécuter quand même*.
3. L'installateur ajoute le pilote WinUSB de Microsoft aux LED seulement. Le joystick lui-même n'est pas touché.

> La version Windows n'a été essayée que sous Wine pour l'instant. Si quelque chose échoue, [dis-le-nous](https://github.com/Artyrix/Starled/issues).

## 2. Relier le jeu

![](images/fr/settings.png)

1. Dans Star Citizen, ouvre **Options**, puis **Comms, FOIP, VR**. Active la télémétrie et copie la phrase secrète.
2. Dans Starled, ouvre **Réglages**, colle-la sous **Liaison avec Star Citizen** et clique sur **Relier**.
3. Monte dans un vaisseau. L'état en haut de la fenêtre passe au vert.

La phrase secrète reste sur ton PC. Ne la publie nulle part, pas même dans un rapport de bug.

## 3. Lui apprendre ta gâchette

Le jeu n'annonce pas tes tirs. Starled les déduit de ta gâchette, montre-lui donc laquelle c'est :

1. Dans **Réglages**, trouve **Boutons suivis**.
2. Sur la ligne **Tir**, clique sur **Apprendre**, puis appuie sur ta gâchette.
3. Fais pareil pour l'autodestruction, et pour quatre boutons à toi si tu veux.

La suite : [Ton premier effet](Ton-premier-effet.md).
