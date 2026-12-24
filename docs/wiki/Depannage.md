# Dépannage

[English](Troubleshooting.md) · **Français**

## Les LED restent éteintes

1. Ouvre **Joysticks**. Chaque base doit indiquer que Starled la pilote.
2. Si elle dit que l'accès doit être autorisé (Linux), clique sur *Autoriser*, puis débranche et rebranche le joystick.
3. Si tu as utilisé **Remettre les joysticks d’usine**, reprends les LED sur la même page.
4. Regarde **Luminosité** dans **Réglages**.

## Les LED s'allument, mais ne suivent pas le jeu

1. Regarde l'état en haut de la fenêtre.
2. Vérifie que la télémétrie est active dans le jeu, puis recolle la phrase secrète dans **Réglages**.
3. Rien dans un menu ou à pied ? C'est normal pour la plupart des effets : monte dans un vaisseau.
4. **Tester en continu** tourne encore, ou tu es sur la page **Test** ? Les deux cachent le jeu.

## Le tir ne fait rien

Apprends ta gâchette à Starled : **Réglages**, ligne **Tir**. L'arme doit aussi être prête : pas de tir en zone d'armistice ni en surchauffe.

## Un effet ne se voit pas

- Est-il coché dans la liste ?
- Ses conditions sont-elles vraies ? Vois [Conditions : si, alors, sinon](Conditions-si-alors.md).
- Un autre effet peut le couvrir. Monte sa **Priorité**.

## Un blueprint ne fait rien

1. Lance **Tester en continu** et suis les valeurs de gauche à droite. La première qui ne bouge pas est la coupable.
2. Le script finit-il par **Allumer**, **Animer** ou **Jouer une fois** ? Sans l'un d'eux, aucune LED ne s'allume.
3. **Jouer une fois** veut un fil blanc ; **Allumer** en veut un rouge, ou aucun.
4. Clique sur un bloc *Jeu* pour lui imposer une valeur et tester le reste.
5. *Des actions tournent en rond* : ajoute un bloc **Attendre** dans la boucle.

## Starled a planté ou s'est figé

Il relance ce qui s'est arrêté et affiche un message. Pour nous aider à corriger :

1. **Réglages**, puis **Copier le rapport**.
2. Colle-le dans un [nouveau ticket](https://github.com/Artyrix/Starled/issues/new) et dis ce que tu faisais.

Le rapport contient les dernières lignes du journal, sans ton nom d'utilisateur ni ta phrase secrète. Le journal complet reste sur ton PC : **Voir le journal**.

## Des couleurs restent après avoir quitté

Débranche le joystick et rebranche-le : elles ne sont pas gardées dedans.
