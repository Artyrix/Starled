# Blocs : Évènements

[English](Blocks-Events.md) · **Français** · [Tous les blocs](Tous-les-blocs.md)

Là où commencent les scripts. Ils envoient des **actions** (fils blancs) quand quelque chose arrive. Leur bouton *Lancer* permet de les faire partir à la main.

[Évènement du jeu](#évènement-du-jeu) · [État qui change](#état-qui-change) · [Condition qui bascule](#condition-qui-bascule) · [Bouton du joystick](#bouton-du-joystick) · [Toutes les…](#toutes-les) · [Au démarrage](#au-démarrage)

## Évènement du jeu

![Évènement du jeu](images/fr/block-evt.png)

**Part une fois, à l'instant où le jeu signale l'évènement.**

Pour ce qui arrive en un instant : un impact, un décollage, un leurre. Il ne retient rien : l'action part une fois, puis le bloc attend le prochain évènement. Pour ce qui dure, prends plutôt **État du jeu**.

> Exemple : Un éclat blanc à chaque impact sur le bouclier.

**Réglages sur le bloc**

- un évènement, voir [Tout ce que le jeu annonce](Ce-que-le-jeu-annonce.md)

| Sorties | Genre |
|---|---|
| (résultat) | Action |

---

## État qui change

![État qui change](images/fr/block-debut.png)

**Part quand un état du jeu commence, puis quand il finit.**

Transforme un état en deux actions. **Commence** part quand l'état débute, **Finit** quand il se termine. Pratique pour jouer une animation au départ du boost et une autre à l'arrêt.

> Exemple : Une animation quand le boost part, une autre quand il s'arrête.

**Réglages sur le bloc**

- un état, voir [Tout ce que le jeu annonce](Ce-que-le-jeu-annonce.md)

| Sorties | Genre |
|---|---|
| Commence | Action |
| Finit | Action |

---

## Condition qui bascule

![Condition qui bascule](images/fr/block-front.png)

**Part à l'instant où la condition devient vraie, ou redevient fausse.**

Même idée, avec n'importe quelle condition que tu fabriques. Relie un fil oui/non à **Condition** : l'action part seulement quand la réponse change, pas à chaque image. Usage typique : **Comparer** la coque à 0,3, puis prévenir une seule fois quand elle passe dessous.

> Exemple : Prévenir une seule fois quand la coque passe sous 30 %.

| Entrées | Genre | Sans fil |
|---|---|---|
| Condition | Oui ou non | non |

| Sorties | Genre |
|---|---|
| Devient vraie | Action |
| Devient fausse | Action |

---

## Bouton du joystick

![Bouton du joystick](images/fr/block-bouton.png)

**Clique sur Apprendre puis appuie sur le bouton voulu. L'outil le regarde, il n'appuie jamais à ta place.**

Clique sur **Apprendre**, puis appuie sur le bouton du joystick. **Appuyé** et **Relâché** sont des actions ; **Tenu** reste vrai tant que ton doigt est dessus, et peut donc servir de condition. Le jeu reçoit toujours le bouton comme d'habitude.

> Exemple : Changer l'ambiance du cockpit avec un bouton libre du joystick.

**Réglages sur le bloc**

- le bouton à regarder

| Sorties | Genre |
|---|---|
| Appuyé | Action |
| Relâché | Action |
| Tenu | Oui ou non |

---

## Toutes les…

![Toutes les…](images/fr/block-chaque.png)

**Part à intervalle régulier, tant que « Actif » est vrai.**

Un métronome. La première action part dès qu'**Actif** devient vrai, puis une toutes les **Secondes**. Quand **Actif** est faux, il s'arrête et repart de zéro la fois suivante.

> Exemple : Un éclat toutes les deux secondes tant qu'un missile approche.

| Entrées | Genre | Sans fil |
|---|---|---|
| Actif | Oui ou non | oui |
| Secondes | Un nombre | 1 |

| Sorties | Genre |
|---|---|
| (résultat) | Action |

---

## Au démarrage

![Au démarrage](images/fr/block-lancement.png)

**Part une fois, quand le blueprint se met en marche.**

Part une fois au lancement de Starled, quand tu actives le blueprint, ou quand tu cliques sur **Relancer**. Sert surtout avec **Changer une variable** pour donner une valeur de départ.

> Exemple : Donner sa valeur de départ à un compteur.

| Sorties | Genre |
|---|---|
| (résultat) | Action |
