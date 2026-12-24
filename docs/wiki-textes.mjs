// Textes du wiki, anglais et français. ‹Nom› = nom affiché dans l'application (clé française), traduit et mis en gras.
// {{…}} = partie fabriquée par docs/faire-guide.mjs : image, blocs, signaux, étapes du guide.

/* Comment marche chaque bloc, au-delà de l'aide affichée dans l'application. */
export const DETAILS = {
  evt: ["Use it for things that happen in an instant: a hit, a takeoff, a decoy. It has no memory: the action leaves once and the block waits for the next event. For things that last, use ‹État du jeu› instead.",
    "Pour ce qui arrive en un instant : un impact, un décollage, un leurre. Il ne retient rien : l'action part une fois, puis le bloc attend le prochain évènement. Pour ce qui dure, prends plutôt ‹État du jeu›."],
  debut: ["Turns a state into two actions. ‹Commence› leaves when the state begins, ‹Finit› when it ends. Handy to play one animation when the boost starts and another when it stops.",
    "Transforme un état en deux actions. ‹Commence› part quand l'état débute, ‹Finit› quand il se termine. Pratique pour jouer une animation au départ du boost et une autre à l'arrêt."],
  front: ["Same idea, but with any condition you build yourself. Connect a yes/no wire to ‹Condition›: the action leaves only when the answer changes, not on every frame. Typical use: ‹Comparer› the hull with 0.3, then warn once when it drops below.",
    "Même idée, avec n'importe quelle condition que tu fabriques. Relie un fil oui/non à ‹Condition› : l'action part seulement quand la réponse change, pas à chaque image. Usage typique : ‹Comparer› la coque à 0,3, puis prévenir une seule fois quand elle passe dessous."],
  bouton: ["Click ‹Apprendre›, then press the button on the joystick. ‹Appuyé› and ‹Relâché› are actions; ‹Tenu› stays true as long as your finger is on the button, so it can be used as a condition. The game still receives the button as usual.",
    "Clique sur ‹Apprendre›, puis appuie sur le bouton du joystick. ‹Appuyé› et ‹Relâché› sont des actions ; ‹Tenu› reste vrai tant que ton doigt est dessus, et peut donc servir de condition. Le jeu reçoit toujours le bouton comme d'habitude."],
  chaque: ["A metronome. The first action leaves as soon as ‹Actif› becomes true, then one every ‹Secondes›. When ‹Actif› is false it stops and starts afresh next time.",
    "Un métronome. La première action part dès qu'‹Actif› devient vrai, puis une toutes les ‹Secondes›. Quand ‹Actif› est faux, il s'arrête et repart de zéro la fois suivante."],
  lancement: ["Leaves once when Starled starts, when you switch the blueprint on, or when you click ‹Relancer›. Mostly used with ‹Changer une variable› to set a starting value.",
    "Part une fois au lancement de Starled, quand tu actives le blueprint, ou quand tu cliques sur ‹Relancer›. Sert surtout avec ‹Changer une variable› pour donner une valeur de départ."],
  axe: ["Click ‹Apprendre›, then move what you want to use: stick, twist, base slider. ‹Position› goes from 0 to 1 and suits an opacity or a color mix. ‹Depuis le centre› goes from −1 to 1, with 0 in the middle: use it for the stick, whose resting place is the center. ‹Zone morte› ignores small movements around it. If the joystick is unplugged, the axis reads as centered. *Since 0.11.0.*",
    "Clique sur ‹Apprendre›, puis bouge ce que tu veux utiliser : manche, torsion, curseur de la base. ‹Position› va de 0 à 1 et convient à une opacité ou à un mélange de couleurs. ‹Depuis le centre› va de −1 à 1, avec 0 au milieu : prends-la pour le manche, qui revient toujours au centre. ‹Zone morte› ignore les petits mouvements autour. Joystick débranché : l'axe est vu au centre. *Depuis la 0.11.0.*"],
  chapeau: ["For the right hat on the grip, marked 40. Pushed diagonally, it gives two directions at once. The left hat, marked 30, sends plain buttons (30 pressed, 31 left, 32 up, 33 right, 34 down): use ‹Bouton du joystick› for it, as {{lien:snake}} does. *Since 0.11.0.*",
    "Pour le chapeau de droite de la poignée, marqué 40. Poussé en diagonale, il donne deux directions à la fois. Celui de gauche, marqué 30, envoie de simples boutons (30 appuyé, 31 gauche, 32 haut, 33 droite, 34 bas) : prends ‹Bouton du joystick› pour lui, comme dans {{lien:snake}}. *Depuis la 0.11.0.*"],
  cran: ["The rotary selector at the bottom right of the base always sits on one of four notches. ‹Cran› gives its number at any time, including right after startup. ‹Change› leaves when you turn it. Connect ‹Cran› to ‹Place› on a list block to give each notch its own color or speed. To switch whole sets of effects, {{lien:notches}} is simpler. *Since 0.11.0.*",
    "Le sélecteur en bas à droite de la base est toujours sur un de ses quatre crans. ‹Cran› donne son numéro à tout moment, même juste après le démarrage. ‹Change› part quand tu le tournes. Relie ‹Cran› à ‹Place› sur un bloc de liste pour donner à chaque cran sa couleur ou sa vitesse. Pour changer tout un ensemble d'effets, {{lien:notches}} est plus simple. *Depuis la 0.11.0.*"],
  rang: ["The wheel at the bottom left of the base has no position of its own: each notch is one short press of button 9 or 10. This block does the counting. Connect one button to ‹Suivant›, the other to ‹Précédent›, and use ‹Place› with a list. ‹Repartir au début› decides what happens after the last place. *Since 0.11.0.*",
    "La molette en bas à gauche de la base n'a pas de position à elle : chaque cran est un court appui sur le bouton 9 ou 10. Ce bloc compte à sa place. Relie un bouton à ‹Suivant›, l'autre à ‹Précédent›, et sers-toi de ‹Place› avec une liste. ‹Repartir au début› décide de ce qui se passe après la dernière. *Depuis la 0.11.0.*"],
  aiguille: ["Like ‹Si… sinon›, with eight ways out instead of two. The action leaves by the output whose number is on ‹Place›; outside 1 to 8, nothing leaves. *Since 0.11.0.*",
    "Comme ‹Si… sinon›, avec huit sorties au lieu de deux. L'action part par la sortie dont le numéro est sur ‹Place› ; en dehors de 1 à 8, rien ne part. *Depuis la 0.11.0.*"],
  parmi: ["Eight numbers in a row, and ‹Place› picks one. Below 1 it gives the first, above 8 the last. Each line can also receive a wire. *Since 0.11.0.*",
    "Huit nombres rangés, et ‹Place› en choisit un. En dessous de 1 il donne le premier, au-dessus de 8 le dernier. Chaque ligne peut aussi recevoir un fil. *Depuis la 0.11.0.*"],
  parmi_c: ["The same with colors. Connected to ‹Sélecteur à crans›, it gives one color per notch. With ‹Position de la LED›, it can even give one color per LED. *Since 0.11.0.*",
    "La même chose avec des couleurs. Relié à ‹Sélecteur à crans›, il donne une couleur par cran. Avec ‹Position de la LED›, il peut même donner une couleur par LED. *Depuis la 0.11.0.*"],
  l_ajoute: ["A real list, that grows as you add to it. Every block with the same name works on the same list, inside this blueprint. Beyond 200 numbers, additions are ignored. Like variables, lists start empty each time Starled starts. *Since 0.11.0.*",
    "Une vraie liste, qui grandit à mesure que tu y ajoutes. Tous les blocs qui portent le même nom travaillent sur la même liste, dans ce blueprint. Au-delà de 200 nombres, les ajouts sont ignorés. Comme les variables, les listes sont vides à chaque démarrage. *Depuis la 0.11.0.*"],
  l_retire: ["Takes away the first number, the last one, or everything. Adding at the end and removing the first keeps only the latest events. The action goes on even if the list was already empty. *Since 0.11.0.*",
    "Enlève le premier nombre, le dernier, ou tout. Ajouter à la fin et retirer le premier permet de ne garder que les derniers évènements. L'action continue même si la liste était déjà vide. *Depuis la 0.11.0.*"],
  l_lit: ["Three answers at once: the number at ‹Place› (the first is 1, and 0 comes out if there is nothing there), how many there are, and whether ‹Nombre cherché› is somewhere in the list. Worked out LED by LED, ‹Contient› can draw a whole shape: this is how {{lien:snake}} shows the snake. *Since 0.11.0.*",
    "Trois réponses à la fois : le nombre à cette ‹Place› (le premier est 1, et il sort 0 s'il n'y a rien), combien il y en a, et si le ‹Nombre cherché› est quelque part dans la liste. Calculé LED par LED, ‹Contient› peut dessiner toute une forme : c'est ainsi que {{lien:snake}} montre le serpent. *Depuis la 0.11.0.*"],
  etat: ["The most used block. Connect it to ‹Actif› on ‹Allumer› or ‹Animer› and the light stays on for as long as the state lasts. All states are listed in {{lien:signals}}.",
    "Le bloc le plus utilisé. Relie-le à ‹Actif› sur ‹Allumer› ou ‹Animer› : la lumière reste tant que l'état dure. Tous les états sont dans {{lien:signals}}."],
  encours: ["Tells you whether another effect or blueprint is lighting LEDs right now. Its red output is a condition; ‹Commence› and ‹Finit› are actions. ‹Délai› keeps it true for a few seconds after the end: useful with short flashes, so that you have time to press a button. An effect that is hidden by another one with a higher priority still counts as playing; one that is switched off does not.",
    "Te dit si un autre effet ou blueprint allume des LED en ce moment. Sa sortie rouge est une condition ; ‹Commence› et ‹Finit› sont des actions. ‹Délai› le garde vrai quelques secondes après la fin : utile avec les flashs courts, pour avoir le temps d'appuyer sur un bouton. Un effet caché par un autre plus prioritaire compte quand même ; un effet désactivé, non."],
  valeur: ["A gauge between 0 (empty) and 1 (full): shield, hull, fuel, speed… Connect it to ‹Dosage› on ‹Mélanger› to change a color, or to ‹Changer d'échelle› to turn it into a speed. Some ships do not report every value: ‹Connue› is then false and the value reads 0.",
    "Une jauge entre 0 (vide) et 1 (plein) : bouclier, coque, carburant, vitesse… Relie-la au ‹Dosage› de ‹Mélanger› pour changer une couleur, ou à ‹Changer d'échelle› pour en faire une vitesse. Certains vaisseaux n'annoncent pas tout : ‹Connue› est alors faux et la valeur vaut 0."],
  mesure: ["A rhythm, in beats per second. Connect it to ‹Fois par seconde› on ‹Onde›: the light then beats with your character's heart, or at the estimated rate of fire of the weapon. The game does not announce shots, so the rate of fire is worked out from the weapon's name.",
    "Un rythme, en coups par seconde. Relie-le à ‹Fois par seconde› sur ‹Onde› : la lumière bat alors avec le cœur de ton personnage, ou à la cadence estimée de l'arme. Le jeu n'annonce pas les tirs : la cadence est déduite du nom de l'arme."],
  marque: ["True while the ship you fly comes from this manufacturer. Combine it with ‹Et› to keep an effect for one brand only.",
    "Vrai tant que le vaisseau piloté vient de ce constructeur. Combine-le avec ‹Et› pour réserver un effet à une marque."],
  vaisseau: ["Compares the ship's internal name with your text, ignoring capitals. *cutlass* matches every Cutlass, *cutlass_black* only the Black. An empty text never matches.",
    "Compare le nom interne du vaisseau à ton texte, sans tenir compte des majuscules. *cutlass* vaut pour tous les Cutlass, *cutlass_black* seulement pour le Black. Un texte vide n'est jamais vrai."],
  et: ["Inputs without a wire count as true, so you can use two or three. Chain several blocks if you need more.",
    "Une entrée sans fil compte comme vraie : tu peux donc en utiliser deux ou trois. Enchaîne plusieurs blocs s'il t'en faut plus."],
  ou: ["Inputs without a wire count as false. Use it to give the same reaction to several situations.",
    "Une entrée sans fil compte comme fausse. Sert à donner la même réaction à plusieurs situations."],
  non: ["True becomes false and false becomes true. Put it before ‹Et› to say *and not*: in flight **and not** in quantum.",
    "Vrai devient faux, faux devient vrai. Place-le avant ‹Et› pour dire *et pas* : en vol **et pas** en quantum."],
  compare: ["Turns numbers into a yes/no. A is usually a game value and B the limit you type in. ‹À peu près égaux› accepts a gap of less than 0.01.",
    "Transforme des nombres en oui/non. A est souvent une valeur du jeu, et B la limite que tu écris. ‹À peu près égaux› accepte un écart de moins de 0,01."],
  choisir: ["A switch for numbers. Often used on a speed or an opacity: 5 in combat, 1 otherwise.",
    "Un aiguillage pour les nombres. Souvent utilisé pour une vitesse ou une opacité : 5 en combat, 1 sinon."],
  choisir_c: ["The same switch, for colors. For a smooth change rather than a sudden one, use ‹Mélanger›.",
    "Le même aiguillage, pour les couleurs. Pour passer en douceur plutôt que d'un coup, prends ‹Mélanger›."],
  branche: ["The *if… then… else* of actions. An action comes in, the block looks at the condition **at that instant**, and sends it out through ‹Vrai› or ‹Faux›. Leave one side without a wire if nothing should happen.",
    "Le *si… alors… sinon* des actions. Une action entre, le bloc regarde la condition **à cet instant**, et la renvoie par ‹Vrai› ou par ‹Faux›. Laisse un côté sans fil si rien ne doit se passer."],
  sequence: ["Starts up to four things from a single action, from 1 to 4, within the same frame. To leave time between them, add ‹Attendre› after an output.",
    "Lance jusqu'à quatre choses avec une seule action, de 1 à 4, dans la même image. Pour laisser du temps entre elles, ajoute ‹Attendre› après une sortie."],
  attendre: ["Holds the action, then lets it go. While it waits, any other action coming in is ignored: ten hits in a row give only one delayed flash.",
    "Retient l'action, puis la laisse partir. Pendant l'attente, toute autre action est ignorée : dix impacts de suite ne donnent qu'un seul éclat retardé."],
  repeter: ["‹Chaque fois› leaves ‹Fois› times, with ‹Secondes entre› between two, then ‹Fini› leaves once. ‹Numéro› gives the current round, starting at 1: use it to change the color each time. A new action starts the count again.",
    "‹Chaque fois› part autant de fois que demandé, avec ‹Secondes entre› entre deux, puis ‹Fini› part une fois. ‹Numéro› donne le tour en cours, à partir de 1 : sers-t'en pour changer de couleur à chaque fois. Une nouvelle action recommence le compte."],
  bascule: ["Works like a light switch: first action through A, second through B, and so on. ‹Sur A› can feed ‹Actif› directly, which makes a button turn a mood on and off.",
    "Marche comme un interrupteur : première action par A, deuxième par B, et ainsi de suite. ‹Sur A› peut alimenter ‹Actif› directement : un bouton allume et éteint alors une ambiance."],
  limite: ["Lets the first action through at once, then blocks the others for ‹Secondes›. Unlike ‹Attendre›, there is no delay. Put it after an event that can come in bursts, such as shield hits.",
    "Laisse passer la première action tout de suite, puis bloque les autres pendant ‹Secondes›. Contrairement à ‹Attendre›, il n'y a pas de retard. À placer après un évènement qui arrive en rafale, comme les impacts."],
  hasard: ["‹Chance de A› goes from 0 (always B) to 1 (always A). Chain two of them to choose between three effects.",
    "‹Chance de A› va de 0 (toujours B) à 1 (toujours A). Enchaînes-en deux pour choisir entre trois effets."],
  mettre: ["Writes a number under a name. Every ‹Variable› block with the same name in this blueprint reads it. Variables are private to their blueprint and forgotten when Starled restarts.",
    "Écrit un nombre sous un nom. Tous les blocs ‹Variable› du même nom dans ce blueprint le lisent. Les variables restent propres à leur blueprint et sont oubliées au redémarrage de Starled."],
  ajouter: ["Adds to the number already kept, then keeps the result between ‹Minimum› and ‹Maximum›. A negative number subtracts. This is how you count hits, for example.",
    "Ajoute au nombre déjà gardé, puis maintient le résultat entre ‹Minimum› et ‹Maximum›. Un nombre négatif retire. C'est ainsi que l'on compte des impacts, par exemple."],
  lire: ["Three ways to use it. **By hand**: move the slider and the value follows live; the two small numbers set its ends. **With a wire** on ‹Valeur›: it follows a result and the slider moves by itself. **From actions**: ‹Changer une variable› and ‹Ajouter à une variable› write to it. Two blocks with the same name are the same variable.",
    "Trois façons de s'en servir. **À la main** : bouge le curseur, la valeur suit en direct ; les deux petits nombres règlent ses extrémités. **Avec un fil** sur ‹Valeur› : elle suit un résultat et le curseur bouge tout seul. **Par des actions** : ‹Changer une variable› et ‹Ajouter à une variable› y écrivent. Deux blocs du même nom sont la même variable."],
  calcul: ["Eight operations. ‹A × B› between two waves gives an uneven beat; ‹Reste de A ÷ B› makes a number go round in circles. Dividing by 0 gives 0.",
    "Huit opérations. ‹A × B› entre deux ondes donne un battement irrégulier ; ‹Reste de A ÷ B› fait tourner un nombre en boucle. Diviser par 0 donne 0."],
  fonction: ["‹1 − x› is the most useful: it turns *full* into *empty*, so a light can grow as a gauge drops. ‹Départ et arrivée doux› softens a movement between 0 and 1.",
    "‹1 − x› est la plus utile : elle change *plein* en *vide*, pour qu'une lumière grandisse quand une jauge baisse. ‹Départ et arrivée doux› adoucit un mouvement entre 0 et 1."],
  plage: ["Reads: *when the number goes from … to …, give … to …*. Example: from 0 to 1, towards 5 to 0.4, gives a wave that beats fast when the shield is empty and slowly when it is full. The result never leaves the target range.",
    "Se lit : *quand le nombre va de … à …, donne … à …*. Exemple : de 0 à 1, vers 5 à 0,4, donne une onde qui bat vite quand le bouclier est vide et lentement quand il est plein. Le résultat ne sort jamais de la plage d'arrivée."],
  lisser: ["The number catches up with its target in about ‹Secondes›. Put it between a game value and a color so that a hit slides instead of jumping.",
    "Le nombre rattrape sa cible en ‹Secondes› environ. Place-le entre une valeur du jeu et une couleur : un impact glisse au lieu de sauter."],
  onde: ["The heart of most animations: a number that goes back and forth between 0 and 1. Connect it to ‹Opacité›, ‹Intensité› or ‹Dosage›. Connect ‹Autour de l'anneau› to ‹Décalage› and the light spins. The five shapes: ‹Douce› breathes, ‹Triangle› goes up and down evenly, ‹Monte puis retombe› climbs then drops, ‹Éclat qui s'éteint› flashes then fades, ‹Tout ou rien› blinks.",
    "Le cœur de la plupart des animations : un nombre qui va et vient entre 0 et 1. Relie-la à ‹Opacité›, ‹Intensité› ou ‹Dosage›. Relie ‹Autour de l'anneau› à ‹Décalage› et la lumière tourne. Les cinq formes : ‹Douce› respire, ‹Triangle› monte et descend régulièrement, ‹Monte puis retombe› grimpe puis tombe, ‹Éclat qui s'éteint› éclate puis faiblit, ‹Tout ou rien› clignote."],
  bruit: ["Random but smooth: perfect for a flame, a tired neon or a damaged cockpit. With ‹Par LED› ticked, each LED flickers on its own; otherwise they all move together.",
    "Au hasard mais en douceur : parfait pour une flamme, un néon fatigué ou un cockpit abîmé. Avec ‹Par LED› coché, chaque LED vacille à sa façon ; sinon, elles bougent ensemble."],
  chrono: ["Counts the seconds while the condition is true and falls back to 0 when it stops. Followed by ‹Changer d'échelle› (from 0 to 3 seconds, towards 0 to 1), it makes a light build up while you fire.",
    "Compte les secondes tant que la condition est vraie, et retombe à 0 quand elle s'arrête. Suivi de ‹Changer d'échelle› (de 0 à 3 secondes, vers 0 à 1), il fait monter une lumière pendant que tu tires."],
  couleur: ["Use it when the same color goes to several blocks: change it once and everything follows. A manufacturer color changes with the ship.",
    "Utile quand une même couleur part vers plusieurs blocs : tu la changes une fois, tout suit. Une couleur de constructeur change avec le vaisseau."],
  melange: ["‹Dosage› decides the mix: 0 gives A, 1 gives B, 0.5 half of each. Connect a game value and the color tells you the state of the ship; connect an ‹Onde› and it pulses.",
    "‹Dosage› décide du mélange : 0 donne A, 1 donne B, 0,5 moitié-moitié. Relie une valeur du jeu et la couleur te dit l'état du vaisseau ; relie une ‹Onde› et elle bat."],
  teinte: ["‹Teinte› runs through the rainbow: 0 red, 0.33 green, 0.66 blue, 1 red again. ‹Saturation› at 0 gives white, ‹Intensité› at 0 gives black.",
    "‹Teinte› parcourt l'arc-en-ciel : 0 rouge, 0,33 vert, 0,66 bleu, 1 de nouveau rouge. ‹Saturation› à 0 donne du blanc, ‹Intensité› à 0 du noir."],
  intensite: ["Makes a color darker while keeping its tint. Different from ‹Opacité› on ‹Allumer›, which lets you see the effects underneath.",
    "Assombrit une couleur en gardant sa teinte. À ne pas confondre avec ‹Opacité› sur ‹Allumer›, qui laisse voir les effets du dessous."],
  led: ["The block that makes effects move. ‹Allumer› works out its color once per LED; this block says which LED it is at. ‹Autour de l'anneau› goes from 0 to 1 clockwise from the top, ‹Gauche → droite› and ‹Avant → pilote› give the place on the base, ‹Stick droit› tells the two joysticks apart. It only makes sense when it leads to ‹Allumer›.",
    "Le bloc qui met les effets en mouvement. ‹Allumer› calcule sa couleur une fois par LED ; ce bloc dit de quelle LED il s'agit. ‹Autour de l'anneau› va de 0 à 1 dans le sens des aiguilles d'une montre, depuis le haut ; ‹Gauche → droite› et ‹Avant → pilote› donnent la place sur la base ; ‹Stick droit› distingue les deux joysticks. Il n'a de sens que s'il mène à ‹Allumer›."],
  allumer: ["Where most blueprints end. Choose the LEDs and the joystick, then give it a color. ‹Opacité› below 1 lets the effects underneath show through. If several blocks paint the same LED, the highest ‹Couche› wins.",
    "Là où finissent la plupart des blueprints. Choisis les LED et le joystick, puis donne-lui une couleur. ‹Opacité› sous 1 laisse voir les effets du dessous. Si plusieurs blocs peignent la même LED, la ‹Couche› la plus haute gagne."],
  animer: ["Plays a ready-made animation, or one of yours, for as long as ‹Actif› is true. ‹Vitesse› is the number of repeats per second. ‹Valeur suivie› drives gauges: connect the shield to it and choose ‹Jauge›.",
    "Joue une animation toute prête, ou une des tiennes, tant qu'‹Actif› est vrai. ‹Vitesse› est le nombre de répétitions par seconde. ‹Valeur suivie› pilote les jauges : relies-y le bouclier et choisis ‹Jauge›."],
  jouer: ["Needs an action (white wire), not a state. The animation lasts ‹Secondes›, then ‹Fini› leaves: connect it to another block to chain animations. ‹Arrêter› cuts it short. A new action starts it again from the beginning.",
    "Il lui faut une action (fil blanc), pas un état. L'animation dure ‹Secondes›, puis ‹Fini› part : relie-le à un autre bloc pour enchaîner. ‹Arrêter› la coupe. Une nouvelle action la reprend au début."],
  note: ["Text only. It travels with the `.led` file, so it is the right place to explain which button to teach or which value to change.",
    "Du texte, rien d'autre. Il voyage avec le fichier `.led` : c'est le bon endroit pour dire quel bouton apprendre ou quelle valeur changer."],
};

/* Ce que fait chaque exemple, fil par fil. */
export const RECETTES = {
  "Éclat quand je tire": ["‹État du jeu› is true while you fire and opens ‹Allumer›. ‹Onde› goes back and forth ten times per second and moves ‹Mélanger› between beige and orange. The ‹Variable› slider sets the speed. **Try:** connect ‹Mesure› (rate of fire) instead of the variable.",
    "‹État du jeu› est vrai pendant que tu tires et ouvre ‹Allumer›. ‹Onde› va et vient dix fois par seconde et déplace ‹Mélanger› entre le beige et l'orange. Le curseur de ‹Variable› règle la vitesse. **À essayer :** relie ‹Mesure› (cadence de tir) à la place de la variable."],
  "Bouton pendant une alerte": ["The button starts the action. ‹Si… sinon› asks ‹Effet en cours› whether the missile alert is playing: if so, a blue explosion; if not, a plain flash. **Try:** choose another effect, or one of your blueprints, in ‹Effet en cours›. **First:** teach your button to the first block.",
    "Le bouton lance l'action. ‹Si… sinon› demande à ‹Effet en cours› si l'alerte missile joue : si oui, une explosion bleue ; sinon, un simple flash. **À essayer :** choisis un autre effet, ou un de tes blueprints, dans ‹Effet en cours›. **D'abord :** apprends ton bouton au premier bloc."],
  "Bouclier qui faiblit": ["The shield value does two jobs at once: it chooses the color, and through ‹Changer d'échelle› it sets the speed of the wave. The emptier the shield, the redder and faster the ring. **Try:** replace the shield with the hull.",
    "La valeur du bouclier fait deux choses à la fois : elle choisit la couleur et, par ‹Changer d'échelle›, elle règle la vitesse de l'onde. Plus le bouclier est vide, plus l'anneau est rouge et rapide. **À essayer :** remplace le bouclier par la coque."],
  "Radar tournant": ["‹Position de la LED› shifts the wave a little for each LED, so the flash runs around the ring instead of lighting it all at once. **Try:** use ‹Gauche → droite› instead of ‹Autour de l'anneau›.",
    "‹Position de la LED› décale un peu l'onde pour chaque LED : l'éclat court autour de l'anneau au lieu de tout allumer d'un coup. **À essayer :** ‹Gauche → droite› à la place d'‹Autour de l'anneau›."],
  "Compteur d'impacts": ["Every hit adds to a variable, and the LEDs show the count. It is a good example of memory: the action writes the number, the light reads it. **Try:** change ‹Maximum›.",
    "Chaque impact ajoute à une variable, et les LED montrent le compte. Un bon exemple de mémoire : l'action écrit le nombre, la lumière le lit. **À essayer :** change ‹Maximum›."],
  "Missile : trois éclats puis gyrophare": ["When the alert begins, ‹Répéter› plays three flashes; the rotating beacon then stays on while the missile is coming. **Try:** more rounds, or a shorter pause.",
    "Quand l'alerte commence, ‹Répéter› joue trois éclats ; le gyrophare reste ensuite allumé tant que le missile approche. **À essayer :** plus de tours, ou une pause plus courte."],
  "Interrupteur d'ambiance": ["One button, two positions: ‹Bascule› remembers which one you are in and keeps the mood on. **First:** teach your button.",
    "Un bouton, deux positions : ‹Bascule› retient celle où tu es et garde l'ambiance allumée. **D'abord :** apprends ton bouton."],
  "Feu de camp": ["‹Vacillement› gives each LED its own random number, which chooses both its color and its strength. **Try:** blue and white for a cold fire.",
    "‹Vacillement› donne à chaque LED son propre nombre au hasard, qui choisit sa couleur et sa force. **À essayer :** du bleu et du blanc pour un feu froid."],
  "Une couleur par cran": ["The rotary selector gives a number from 1 to 4, and the list turns it into a color. Nothing else is needed. **Try:** replace ‹Couleur dans une liste› with ‹Nombre dans une liste› and drive the speed of an ‹Onde›.",
    "Le sélecteur donne un nombre de 1 à 4, et la liste en fait une couleur. Il n'en faut pas plus. **À essayer :** remplace ‹Couleur dans une liste› par ‹Nombre dans une liste› et pilote la vitesse d'une ‹Onde›."],
  "Curseur de luminosité": ["The slider position goes straight to ‹Opacité›: it dims the light by hand. **First:** click ‹Apprendre› on the first block and move the slider. **Try:** connect it to ‹Dosage› on ‹Mélanger› to slide from one color to another.",
    "La position du curseur va droit dans ‹Opacité› : il tamise la lumière à la main. **D'abord :** clique sur ‹Apprendre› dans le premier bloc et bouge le curseur. **À essayer :** relie-le au ‹Dosage› de ‹Mélanger› pour glisser d'une couleur à une autre."],
  "Molette de couleurs": ["The wheel only sends presses, so ‹Avancer dans une liste› remembers where you are. **Try:** untick ‹Repartir au début›, or change the number of places.",
    "La molette n'envoie que des appuis : ‹Avancer dans une liste› retient donc où tu en es. **À essayer :** décoche ‹Repartir au début›, ou change le nombre de places."],
};

/* Pages : [identifiant, [nom de page, titre, texte] en anglais, puis en français]. */
export const PAGES = [
["home", ["Home", "Starled", `**English** · [Français](Accueil.md)

Starled lights your Thrustmaster SOL-R joysticks with what happens to your ship in Star Citizen. This wiki explains everything, from the first launch to your own scripts.

{{image:blueprint-8}}

## Where to start

| You want to… | Go to |
|---|---|
| Install it and connect the game | {{lien:install}} |
| Make a first effect, in two minutes | {{lien:effect}} |
| Make a first script with blocks | {{lien:blueprint}} |
| React only if a button is held or another effect is playing | {{lien:conditions}} |
| Change mood by turning a selector on the base | {{lien:notches}} |
| Know what a block does | {{lien:blocks}} |
| Start from a working example | {{lien:recipes}} |
| See everything the game can report | {{lien:signals}} |
| Fix a problem | {{lien:help}} |
| See how far blueprints can go | {{lien:snake}} |

## The idea in three sentences

1. The game reports **what happens**: a hit, a missile, the shield at 40%.
2. An **effect** or a **blueprint** decides what to do with it.
3. The **LEDs** show it, on the joysticks and on screen at the same time.

> The same guide, shorter, is inside the app: ‹Guide› tab. It exists in English, French, German and Spanish.`],
 ["Accueil", "Starled", `[English](Home.md) · **Français**

Starled éclaire tes joysticks Thrustmaster SOL-R avec ce qui arrive à ton vaisseau dans Star Citizen. Ce wiki explique tout, du premier lancement à tes propres scripts.

{{image:blueprint-8}}

## Par où commencer

| Tu veux… | Va voir |
|---|---|
| L'installer et relier le jeu | {{lien:install}} |
| Faire un premier effet, en deux minutes | {{lien:effect}} |
| Faire un premier script avec des blocs | {{lien:blueprint}} |
| Réagir seulement si un bouton est tenu ou si un autre effet joue | {{lien:conditions}} |
| Changer d'ambiance en tournant un sélecteur de la base | {{lien:notches}} |
| Savoir à quoi sert un bloc | {{lien:blocks}} |
| Partir d'un exemple qui marche | {{lien:recipes}} |
| Voir tout ce que le jeu peut annoncer | {{lien:signals}} |
| Régler un problème | {{lien:help}} |
| Voir jusqu'où vont les blueprints | {{lien:snake}} |

## L'idée en trois phrases

1. Le jeu annonce **ce qui se passe** : un impact, un missile, le bouclier à 40 %.
2. Un **effet** ou un **blueprint** décide quoi en faire.
3. Les **LED** le montrent, sur les joysticks et à l'écran en même temps.

> Le même guide, en plus court, est dans l'application : onglet ‹Guide›. Il existe en français, anglais, allemand et espagnol.`]],

["install", ["Installation", "Installation", `You need one or two Thrustmaster SOL-R bases, Star Citizen 5.0 or later, and Linux (x86-64) or Windows 10/11.

## 1. Install Starled

Download the [latest version](https://github.com/Artyrix/Starled/releases/latest).

**On Linux**

1. Take \`Starled-<version>-x86_64.AppImage\`.
2. Allow it to run: right-click the file, *Properties*, *Allow executing as a program*. Or in a terminal: \`chmod +x Starled-*.AppImage\`.
3. Open it. It installs itself in your menu and on the desktop, and starts with your session.
4. If the panel says the LEDs must be allowed, click *Allow*. Your system asks for your password once.

**On Windows**

1. Plug the joysticks in.
2. Open \`Starled-Setup-<version>.exe\`. It is not signed, so SmartScreen may warn you: *More info*, then *Run anyway*.
3. The installer adds Microsoft's WinUSB driver to the LEDs only. The joystick itself is not touched.

> The Windows version has only been tested under Wine so far. If something fails, [tell us](https://github.com/Artyrix/Starled/issues).

## 2. Connect the game

{{image:settings}}

1. In Star Citizen, open **Options**, then **Comms, FOIP, VR**. Turn telemetry on and copy the passphrase.
2. In Starled, open ‹Réglages›, paste it under ‹Liaison avec Star Citizen› and click ‹Relier›.
3. Get into a ship. The status at the top of the window turns green.

The passphrase stays on your PC. Never post it anywhere, not even in a bug report.

## 3. Teach it your trigger

The game does not announce your shots. Starled works them out from your trigger, so show it which one it is:

1. In ‹Réglages›, find ‹Boutons suivis›.
2. On the ‹Tir› line, click ‹Apprendre›, then press your trigger.
3. Do the same for self-destruct, and for up to four buttons of your own.

Next: {{lien:effect}}.`],
 ["Installer-Starled", "Installer Starled", `Il te faut une ou deux bases Thrustmaster SOL-R, Star Citizen 5.0 ou plus récent, et Linux (x86-64) ou Windows 10/11.

## 1. Installer Starled

Télécharge la [dernière version](https://github.com/Artyrix/Starled/releases/latest).

**Sous Linux**

1. Prends \`Starled-<version>-x86_64.AppImage\`.
2. Autorise-le à s'exécuter : clic droit sur le fichier, *Propriétés*, *Autoriser l'exécution*. Ou dans un terminal : \`chmod +x Starled-*.AppImage\`.
3. Ouvre-le. Il s'installe dans ton menu et sur le bureau, et démarre avec ta session.
4. Si le panneau dit que les LED doivent être autorisées, clique sur *Autoriser*. Ton système demande ton mot de passe une fois.

**Sous Windows**

1. Branche les joysticks.
2. Ouvre \`Starled-Setup-<version>.exe\`. Il n'est pas signé, SmartScreen peut donc t'avertir : *Informations complémentaires*, puis *Exécuter quand même*.
3. L'installateur ajoute le pilote WinUSB de Microsoft aux LED seulement. Le joystick lui-même n'est pas touché.

> La version Windows n'a été essayée que sous Wine pour l'instant. Si quelque chose échoue, [dis-le-nous](https://github.com/Artyrix/Starled/issues).

## 2. Relier le jeu

{{image:settings}}

1. Dans Star Citizen, ouvre **Options**, puis **Comms, FOIP, VR**. Active la télémétrie et copie la phrase secrète.
2. Dans Starled, ouvre ‹Réglages›, colle-la sous ‹Liaison avec Star Citizen› et clique sur ‹Relier›.
3. Monte dans un vaisseau. L'état en haut de la fenêtre passe au vert.

La phrase secrète reste sur ton PC. Ne la publie nulle part, pas même dans un rapport de bug.

## 3. Lui apprendre ta gâchette

Le jeu n'annonce pas tes tirs. Starled les déduit de ta gâchette, montre-lui donc laquelle c'est :

1. Dans ‹Réglages›, trouve ‹Boutons suivis›.
2. Sur la ligne ‹Tir›, clique sur ‹Apprendre›, puis appuie sur ta gâchette.
3. Fais pareil pour l'autodestruction, et pour quatre boutons à toi si tu veux.

La suite : {{lien:effect}}.`]],

["effect", ["Your-first-effect", "Your first effect", `**The goal:** a red flash on the ring when your hull is hit.

An effect is one sentence: *when* this happens, play *that animation* on *those LEDs*, in *these colors*.

### 1. Create it

Open ‹Effets›, choose a category, then click ‹Nouvel effet› below the list. Type a name.

{{image:effect-1}}

### 2. Choose when

In ‹Quand›, choose ‹Coque touchée›. The menu has two parts:

- **Events** happen once: a hit, a takeoff. The effect plays for ‹Durée›, then stops.
- **States** last: in quantum, landing gear down. The effect plays for as long as it is true.

{{image:effect-2}}

### 3. Choose the animation

In ‹Animation›, choose ‹Flash›. The form adapts: a gauge asks which value to follow, a rotation asks for a speed.

### 4. Choose the LEDs

Double-click ‹Anneau›: only the ring stays selected.

- **One click** on a group adds or removes it.
- **Double-click** keeps only that one.
- **The row of eight numbers** picks the buttons one by one.
- You can also click the LEDs on the drawing.

{{image:effect-3}}

### 5. Choose the colors

Click a color. At the top are the **manufacturer** colors: they change with your ship. Below are **fixed** colors. Take a fixed red.

{{image:effect-4}}

### 6. Try it

Click ‹Tester en continu›: the effect plays in a loop on your real joysticks, without the game. Move ‹Vitesse› and ‹Durée› while it runs.

{{image:effect-5}}

### 7. Set the priority

If two effects want the same LED, the highest ‹Priorité› wins. Keep alerts above 70 and background moods below 20.

## Going further

- Add a condition, such as *only while I hold this button*: {{lien:conditions}}.
- Repaint the animation yourself: click ‹Personnaliser›, then see {{lien:animations}}.
- When a simple effect is no longer enough: {{lien:blueprint}}.`],
 ["Ton-premier-effet", "Ton premier effet", `**Le but :** un flash rouge sur l'anneau quand ta coque est touchée.

Un effet tient en une phrase : *quand* ceci arrive, joue *cette animation* sur *ces LED*, avec *ces couleurs*.

### 1. Le créer

Ouvre ‹Effets›, choisis une catégorie, puis clique sur ‹Nouvel effet› sous la liste. Donne-lui un nom.

{{image:effect-1}}

### 2. Choisir quand

Dans ‹Quand›, choisis ‹Coque touchée›. Le menu a deux parties :

- Les **évènements** arrivent une fois : un impact, un décollage. L'effet joue pendant ‹Durée›, puis s'arrête.
- Les **états** durent : en quantum, train sorti. L'effet joue tant que c'est vrai.

{{image:effect-2}}

### 3. Choisir l'animation

Dans ‹Animation›, choisis ‹Flash›. Le formulaire s'adapte : une jauge demande quelle valeur suivre, une rotation demande une vitesse.

### 4. Choisir les LED

Double-clique sur ‹Anneau› : seul l'anneau reste choisi.

- **Un clic** sur un groupe l'ajoute ou le retire.
- **Un double-clic** ne garde que celui-là.
- **La rangée de huit numéros** choisit les boutons un par un.
- Tu peux aussi cliquer sur les LED du dessin.

{{image:effect-3}}

### 5. Choisir les couleurs

Clique sur une couleur. En haut, celles du **constructeur** : elles changent avec ton vaisseau. En dessous, les couleurs **fixes**. Prends un rouge fixe.

{{image:effect-4}}

### 6. L'essayer

Clique sur ‹Tester en continu› : l'effet tourne en boucle sur tes vrais joysticks, sans le jeu. Bouge ‹Vitesse› et ‹Durée› pendant qu'il joue.

{{image:effect-5}}

### 7. Régler la priorité

Si deux effets veulent la même LED, la ‹Priorité› la plus haute gagne. Garde les alertes au-dessus de 70 et les ambiances de fond sous 20.

## Aller plus loin

- Ajouter une condition, comme *seulement pendant que je tiens ce bouton* : {{lien:conditions}}.
- Repeindre l'animation toi-même : clique sur ‹Personnaliser›, puis vois {{lien:animations}}.
- Quand un effet simple ne suffit plus : {{lien:blueprint}}.`]],

["blueprint", ["Your-first-blueprint", "Your first blueprint", `**The goal:** when you fire, the thumb LED of the right joystick pulses from beige to orange.

A blueprint is a small program made of blocks. You read it from left to right: **what happens → what you make of it → the LEDs**.

### 1. Open an empty canvas

In ‹Blueprints›, open ‹Mes blueprints ▾›, then ‹Nouveau blueprint…› and ‹Vide›.

{{image:blueprint-1}}

### 2. Say when

Right-click the canvas and type *state*: add ‹État du jeu›, then choose ‹Tir des armes› in it. The block is true for as long as you fire.

{{image:blueprint-2}}

### 3. Say where

Add ‹Allumer›. In ‹LED›, double-click ‹Dessus (pouce)›. In ‹Stick›, choose ‹Droite›.

{{image:blueprint-3}}

### 4. Connect them

Drag from the red socket of ‹État du jeu› to ‹Actif›. Red goes with red: it is a yes/no. **You already have a working script**: the thumb lights up when you fire.

{{image:blueprint-4}}

### 5. Add two colors

Add ‹Mélanger›. Put beige in A and orange in B, then connect it to ‹Couleur› on ‹Allumer›. For now the color sits halfway, because ‹Dosage› is 0.5.

{{image:blueprint-5}}

### 6. Make it move

Add ‹Onde›, choose ‹Monte puis retombe› and type 10 in ‹Fois par seconde›. Connect it to ‹Dosage›: the mix now goes from beige to orange ten times per second.

{{image:blueprint-6}}

### 7. Try it

Click ‹Tester en continu›. The numbers on the blocks move and active wires light up: this is the best way to understand what a script does. Click a block to read what it is for.

{{image:blueprint-7}}

### 8. Add a control

Add ‹Variable›, set its ends to 1 and 15, and connect it to ‹Fois par seconde›. Its slider now sets the speed, live.

{{image:blueprint-8}}

For it to work in the game, teach Starled your trigger first: ‹Réglages›, ‹Tir› line.

> **Stuck?** In the app, the ‹Guide› tab opens the finished example in one click.

## Three habits that help

- **Test after every wire.** You see at once which one broke something.
- **Start from the LEDs** if you are lost: what color do they get, and where does it come from?
- **Write a ‹Note›** for yourself, or for the people you share it with.

Next: {{lien:wires}}, {{lien:conditions}}, {{lien:blocks}}.`],
 ["Ton-premier-blueprint", "Ton premier blueprint", `**Le but :** quand tu tires, le pouce du joystick droit bat du beige à l'orange.

Un blueprint est un petit programme fait de blocs. Il se lit de gauche à droite : **ce qui se passe → ce que tu en fais → les LED**.

### 1. Ouvrir un plan vide

Dans ‹Blueprints›, ouvre ‹Mes blueprints ▾›, puis ‹Nouveau blueprint…› et ‹Vide›.

{{image:blueprint-1}}

### 2. Dire quand

Clic droit sur le plan et tape *état* : ajoute ‹État du jeu›, puis choisis ‹Tir des armes› dedans. Le bloc est vrai tant que tu tires.

{{image:blueprint-2}}

### 3. Dire où

Ajoute ‹Allumer›. Dans ‹LED›, double-clique sur ‹Dessus (pouce)›. Dans ‹Stick›, choisis ‹Droite›.

{{image:blueprint-3}}

### 4. Les relier

Tire un fil de la prise rouge d'‹État du jeu› jusqu'à ‹Actif›. Le rouge va avec le rouge : c'est un oui/non. **Tu as déjà un script qui marche** : le pouce s'allume quand tu tires.

{{image:blueprint-4}}

### 5. Ajouter deux couleurs

Ajoute ‹Mélanger›. Mets un beige en A et un orange en B, puis relie-le à ‹Couleur› sur ‹Allumer›. Pour l'instant la couleur reste à mi-chemin, car ‹Dosage› vaut 0,5.

{{image:blueprint-5}}

### 6. La faire bouger

Ajoute ‹Onde›, choisis ‹Monte puis retombe› et écris 10 dans ‹Fois par seconde›. Relie-la à ‹Dosage› : le mélange passe du beige à l'orange dix fois par seconde.

{{image:blueprint-6}}

### 7. L'essayer

Clique sur ‹Tester en continu›. Les nombres bougent sur les blocs et les fils actifs s'allument : c'est la meilleure façon de comprendre ce que fait un script. Clique sur un bloc pour lire à quoi il sert.

{{image:blueprint-7}}

### 8. Ajouter un réglage

Ajoute ‹Variable›, mets ses extrémités à 1 et 15, et relie-la à ‹Fois par seconde›. Son curseur règle maintenant la vitesse, en direct.

{{image:blueprint-8}}

Pour que ça marche en jeu, apprends d'abord ta gâchette à Starled : ‹Réglages›, ligne ‹Tir›.

> **Bloqué ?** Dans l'application, l'onglet ‹Guide› ouvre l'exemple terminé en un clic.

## Trois habitudes utiles

- **Teste après chaque fil.** Tu vois tout de suite lequel a cassé quelque chose.
- **Pars des LED** si tu es perdu : quelle couleur reçoivent-elles, et d'où vient-elle ?
- **Écris une ‹Note›**, pour toi ou pour ceux avec qui tu partages.

La suite : {{lien:wires}}, {{lien:conditions}}, {{lien:blocks}}.`]],

["conditions", ["Conditions", "Conditions: if, then, else", `*I press this button while that effect is playing, so do something else.* That is a condition. It can be about three things, which you can combine:

| Condition | True while… |
|---|---|
| **A button** | you hold this joystick button |
| **An effect or a blueprint** | it is playing, whatever started it |
| **A game state** | it lasts: in combat, landed, shields off… |

None of them is required: an effect can depend on another effect alone, with no button at all.

## The simple way: in an effect

{{image:condition-menu}}

1. Open an effect. On the ‹Seulement si› line, click ‹+ Condition›.
2. Choose a button to teach, an effect, or a game state.
3. Add others if you need to, up to four. **All** of them must be true.
4. Click a condition to ask for the **opposite**. It turns red.

{{image:condition-effect}}

This one reads: *when the hull is hit, only if the missile alert is playing and I am not holding button 5*.

**When are conditions checked?**

- With an **event**, at the moment it happens. Letting go of the button afterwards does not stop the flash.
- With a **state**, all the time. The effect starts when everything is true and stops as soon as something is not.

**To react to a condition alone**, set ‹Quand› to ‹Toujours›: the effect plays whenever the conditions are true.

## The complete way: in a blueprint

An effect can only play or not play. For an **else**, a delay or a counter, use blocks:

{{image:condition-blueprint}}

1. ‹Bouton du joystick› sends the action when you press.
2. ‹Effet en cours› answers the question *is it playing?*
3. ‹Si… sinon› sends the action to ‹Vrai› or ‹Faux›.
4. Each side plays its own animation.

Replace the first block to start from something else: ‹Évènement du jeu› for a hit, or the ‹Commence› output of ‹Effet en cours› to react to the effect itself, without any button.

### Common conditions

| You want | Blocks |
|---|---|
| A **and** B | ‹Et› |
| A **or** B | ‹Ou› |
| A **but not** B | ‹Non› on B, then ‹Et› |
| Shield under 30% | ‹Valeur du jeu› → ‹Comparer› |
| Warn only once | the condition → ‹Condition qui bascule› |
| Up to 2 seconds after an effect | ‹Effet en cours› with ‹Délai› at 2 |
| Held for more than a second | ‹Tenu› → ‹Chronomètre› → ‹Comparer› |`],
 ["Conditions-si-alors", "Conditions : si, alors, sinon", `*J'appuie sur ce bouton pendant que tel effet joue, alors fais autre chose.* C'est une condition. Elle peut porter sur trois choses, que tu peux combiner :

| Condition | Vraie tant que… |
|---|---|
| **Un bouton** | tu tiens ce bouton du joystick |
| **Un effet ou un blueprint** | il est en train de jouer, quoi qui l'ait lancé |
| **Un état du jeu** | il dure : en combat, posé, boucliers coupés… |

Aucune n'est obligatoire : un effet peut dépendre d'un autre effet seul, sans aucun bouton.

## La façon simple : dans un effet

{{image:condition-menu}}

1. Ouvre un effet. Sur la ligne ‹Seulement si›, clique sur ‹+ Condition›.
2. Choisis un bouton à apprendre, un effet, ou un état du jeu.
3. Ajoutes-en d'autres si besoin, jusqu'à quatre. **Toutes** doivent être vraies.
4. Clique sur une condition pour demander le **contraire**. Elle devient rouge.

{{image:condition-effect}}

Celui-ci se lit : *quand la coque est touchée, seulement si l'alerte missile joue et que je ne tiens pas le bouton 5*.

**Quand les conditions sont-elles regardées ?**

- Avec un **évènement**, à l'instant où il arrive. Relâcher le bouton ensuite ne coupe pas le flash.
- Avec un **état**, tout le temps. L'effet démarre quand tout est vrai et s'arrête dès que ce n'est plus le cas.

**Pour réagir à une condition seule**, mets ‹Quand› sur ‹Toujours› : l'effet joue dès que les conditions sont vraies.

## La façon complète : dans un blueprint

Un effet ne sait que jouer ou ne pas jouer. Pour un **sinon**, un délai ou un compteur, prends des blocs :

{{image:condition-blueprint}}

1. ‹Bouton du joystick› envoie l'action quand tu appuies.
2. ‹Effet en cours› répond à la question *est-ce qu'il joue ?*
3. ‹Si… sinon› envoie l'action vers ‹Vrai› ou ‹Faux›.
4. Chaque côté joue sa propre animation.

Remplace le premier bloc pour partir d'autre chose : ‹Évènement du jeu› pour un impact, ou la sortie ‹Commence› d'‹Effet en cours› pour réagir à l'effet lui-même, sans aucun bouton.

### Conditions courantes

| Tu veux | Blocs |
|---|---|
| A **et** B | ‹Et› |
| A **ou** B | ‹Ou› |
| A **mais pas** B | ‹Non› sur B, puis ‹Et› |
| Bouclier sous 30 % | ‹Valeur du jeu› → ‹Comparer› |
| Prévenir une seule fois | la condition → ‹Condition qui bascule› |
| Jusqu'à 2 secondes après un effet | ‹Effet en cours› avec ‹Délai› à 2 |
| Tenu plus d'une seconde | ‹Tenu› → ‹Chronomètre› → ‹Comparer› |`]],

["notches", ["Axes-notches-presets", "Axes, notches and presets", `*Since Starled 0.11.0.*

Everything that moves on your joysticks can act on the LEDs. The game still receives all of it: Starled only listens.

## One mood per notch

A **preset** remembers which effects and blueprints are on, and the brightness. Combat, cruise, stealth: turn the selector on the base and everything follows.

{{image:presets}}

1. In ‹Effets› and ‹Blueprints›, tick what you want to see.
2. Open ‹Presets› and click ‹Nouveau preset›. It copies what is on.
3. Give it a name, click ‹Apprendre›, then turn the selector to the notch you want.
4. Adjust its list and brightness on the right. Repeat for the other notches.

At startup, Starled reads the position of the selector and applies the matching preset. An effect created later is left alone by older presets until you tick or untick it there.

## With the wheel

The wheel at the bottom left of the base sends one press per notch. With at least two presets, teach it to ‹Suivant› and ‹Précédent› at the bottom of the list: it goes through your presets in order. Any other button works too.

## Which number is what

| On the joystick | What Starled sees |
|---|---|
| Rotary selector of the base | buttons 20 to 23, one of them always held |
| Wheel of the base | button 9 or 10 at each notch, 11 when pressed |
| Slider of the base | an axis |
| Stick, twist | axes |
| Left hat of the grip (30) | buttons: 30 pressed, 31 left, 32 up, 33 right, 34 down |
| Right hat of the grip (40) | the ‹Chapeau› block |

This is the right-handed layout, from the Thrustmaster manual. ‹Apprendre› saves you from looking up any of it.

## In a blueprint

- ‹Axe du joystick› gives a position: brightness, color, speed.
- ‹Sélecteur à crans› with ‹Couleur dans une liste›: one color per notch.
- ‹Avancer dans une liste› for the wheel, which has no position of its own.

Three examples do exactly that in {{lien:recipes}}.`],
 ["Axes-crans-presets", "Axes, crans et presets", `*Depuis Starled 0.11.0.*

Tout ce qui bouge sur tes joysticks peut agir sur les LED. Le jeu reçoit toujours tout : Starled ne fait qu'écouter.

## Une ambiance par cran

Un **preset** retient quels effets et quels blueprints sont allumés, et la luminosité. Combat, croisière, discret : tourne le sélecteur de la base et tout suit.

{{image:presets}}

1. Dans ‹Effets› et ‹Blueprints›, coche ce que tu veux voir.
2. Ouvre ‹Presets› et clique sur ‹Nouveau preset›. Il copie ce qui est allumé.
3. Donne-lui un nom, clique sur ‹Apprendre›, puis tourne le sélecteur sur le cran voulu.
4. Ajuste sa liste et sa luminosité à droite. Recommence pour les autres crans.

Au démarrage, Starled lit la position du sélecteur et applique le bon preset. Un effet créé plus tard n'est pas touché par les presets plus anciens, tant que tu ne l'y coches ou décoches pas.

## Avec la molette

La molette en bas à gauche de la base fait un appui à chaque cran. Dès que tu as deux presets, apprends-la à ‹Suivant› et ‹Précédent›, en bas de la liste : elle les parcourt dans l'ordre. N'importe quel autre bouton marche aussi.

## Quel numéro pour quoi

| Sur le joystick | Ce que voit Starled |
|---|---|
| Sélecteur de la base | boutons 20 à 23, dont un toujours enfoncé |
| Molette de la base | bouton 9 ou 10 à chaque cran, 11 quand on appuie |
| Curseur de la base | un axe |
| Manche, torsion | des axes |
| Chapeau gauche de la poignée (30) | des boutons : 30 appuyé, 31 gauche, 32 haut, 33 droite, 34 bas |
| Chapeau droit de la poignée (40) | le bloc ‹Chapeau› |

C'est la disposition pour droitier, d'après le manuel Thrustmaster. ‹Apprendre› t'évite d'avoir à chercher tout ça.

## Dans un blueprint

- ‹Axe du joystick› donne une position : luminosité, couleur, vitesse.
- ‹Sélecteur à crans› avec ‹Couleur dans une liste› : une couleur par cran.
- ‹Avancer dans une liste› pour la molette, qui n'a pas de position à elle.

Trois exemples font exactement ça dans {{lien:recipes}}.`]],

["wires", ["Wires-and-controls", "Wires and controls", `{{guide:fils}}

## Actions or values?

This is the only real difficulty, so take a minute over it.

- An **action** (white) is a moment. *A hit has just landed.* It passes through blocks one after the other, then it is over. ‹Jouer une fois› needs one.
- A **value** (red, green, yellow) is always there. *The shield is at 0.4.* It is worked out again on every frame. ‹Allumer› and ‹Animer› need one.

| You have | You want | Use |
|---|---|---|
| a condition | an action when it changes | ‹Condition qui bascule› |
| an action | a condition that lasts | ‹Bascule›, or a variable |

## What Starled refuses

- **Two sockets of different kinds.** A color does not fit on a number.
- **Two value wires on the same input.** The new one replaces the old one. An action input accepts as many as you like.
- **A value that depends on itself.** To keep a number from one frame to the next, use a variable.`],
 ["Fils-et-gestes", "Les fils et les gestes", `{{guide:fils}}

## Action ou valeur ?

C'est la seule vraie difficulté, prends une minute pour la lire.

- Une **action** (blanc) est un moment. *Un impact vient d'arriver.* Elle traverse les blocs l'un après l'autre, puis c'est fini. ‹Jouer une fois› en a besoin.
- Une **valeur** (rouge, vert, jaune) est toujours là. *Le bouclier est à 0,4.* Elle est recalculée à chaque image. ‹Allumer› et ‹Animer› en ont besoin.

| Tu as | Tu veux | Prends |
|---|---|---|
| une condition | une action quand elle change | ‹Condition qui bascule› |
| une action | une condition qui dure | ‹Bascule›, ou une variable |

## Ce que Starled refuse

- **Deux prises de genres différents.** Une couleur ne va pas sur un nombre.
- **Deux fils de valeur sur la même entrée.** Le nouveau remplace l'ancien. Une entrée d'action en accepte autant que tu veux.
- **Une valeur qui dépend d'elle-même.** Pour garder un nombre d'une image à l'autre, prends une variable.`]],

["blocks", ["Blocks", "All blocks", `The {{nombre}} blocks, by family. Each page shows the block, what it is for, how it works, and all its sockets.

{{familles}}

**Reading the tables.** *Without a wire* is the value used when nothing is connected; you can change it directly on the block. Kinds are explained in {{lien:wires}}.`],
 ["Tous-les-blocs", "Tous les blocs", `Les {{nombre}} blocs, par famille. Chaque page montre le bloc, à quoi il sert, comment il marche, et toutes ses prises.

{{familles}}

**Lire les tableaux.** *Sans fil* est la valeur utilisée quand rien n'est relié ; tu peux la changer directement sur le bloc. Les genres sont expliqués dans {{lien:wires}}.`]],

["recipes", ["Recipes", "Recipes", `These blueprints come with Starled. Open one with ‹Mes blueprints ▾› then ‹Nouveau blueprint…›, run ‹Tester en continu›, and change things to see what happens.

{{recettes}}

## Sharing yours

‹Mes blueprints ▾› → ‹Partager› gives you a \`.led\` file. Send it as it is: the other person opens it with ‹Importer›, or drops it on the canvas. It contains only the blocks, nothing about you or your PC.`],
 ["Recettes", "Recettes", `Ces blueprints sont fournis avec Starled. Ouvre-en un avec ‹Mes blueprints ▾› puis ‹Nouveau blueprint…›, lance ‹Tester en continu›, et change des choses pour voir ce qui se passe.

{{recettes}}

## Partager les tiens

‹Mes blueprints ▾› → ‹Partager› te donne un fichier \`.led\`. Envoie-le tel quel : l'autre l'ouvre avec ‹Importer›, ou le lâche sur le plan. Il ne contient que les blocs, rien sur toi ni sur ton PC.`]],

["animations", ["Animations", "Animations", `Paint your own animations, step by step and LED by LED.

{{image:animations}}

1. In ‹Nouvelle animation…›, start from an empty one or from a ready-made one.
2. Take a color on the right, then click or drag over the LEDs. Right-click an LED to pick its color.
3. ‹Ajouter une étape› copies the current step: change only what moves.
4. Each step has its own duration. ‹Fondu› blends it into the next one.
5. ‹Tester en continu› plays it on the joysticks.

Your animation then appears in effects and in the ‹Animer› and ‹Jouer une fois› blocks, under *My animations*.

**The quickest way:** open an effect you like and click ‹Personnaliser›. Its animation becomes steps that you can repaint.

An animation holds up to 60 steps, from 20 ms to 10 s each.`],
 ["Animations-par-etapes", "Animations", `Peins tes propres animations, étape par étape et LED par LED.

{{image:animations}}

1. Dans ‹Nouvelle animation…›, pars d'une page vide ou d'une animation toute prête.
2. Prends une couleur à droite, puis clique ou glisse sur les LED. Clic droit sur une LED pour reprendre sa couleur.
3. ‹Ajouter une étape› copie l'étape en cours : ne change que ce qui bouge.
4. Chaque étape a sa durée. ‹Fondu› la fait glisser vers la suivante.
5. ‹Tester en continu› la joue sur les joysticks.

Ton animation apparaît ensuite dans les effets et dans les blocs ‹Animer› et ‹Jouer une fois›, sous *Mes animations*.

**Le plus rapide :** ouvre un effet qui te plaît et clique sur ‹Personnaliser›. Son animation devient des étapes que tu peux repeindre.

Une animation compte jusqu'à 60 étapes, de 20 ms à 10 s chacune.`]],

["pages", ["Other-pages", "The other pages", `## Manufacturers

{{image:ships}}

Each brand has its colors, its lighting and its start-up animation. With ‹Automatique, selon le vaisseau›, Starled follows the ship you fly. Click a brand to look at it or to change its colors: every effect that uses a manufacturer color follows.

## Test

{{image:test}}

A fake ship, to try everything without the game. Get on board, power up, then trigger hits, missiles or quantum travel. ‹Jouer une scène complète› plays it all in a row. While you are on this page the real game is ignored.

## Joysticks

{{image:joysticks}}

- **Joystick LEDs**: the state of each base. This is where to look if one stays dark.
- **Factory lighting**: ‹Remettre les joysticks d’usine› hands the LEDs back to Thrustmaster. Your effects are kept. Do it outside a game: the joysticks restart for a moment.
- **Single joystick** (beta, Linux): merges your devices into one that survives USB port changes. You bind your controls again once.

## Settings

{{image:settings}}

- ‹Boutons suivis›: your trigger, self-destruct and four buttons of your own.
- ‹Liaison avec Star Citizen›: the passphrase.
- ‹Luminosité› and ‹Teintes des LED›: raise the tint if pastel colors look white on your joysticks.
- ‹Dossier du jeu›: the LIVE folder, used to know when your ship is destroyed.
- ‹Sauvegarde›: export everything to a file, or bring it back.
- ‹Voir le journal› and ‹Copier le rapport›: see {{lien:help}}.`],
 ["Les-autres-pages", "Les autres pages", `## Constructeurs

{{image:ships}}

Chaque marque a ses couleurs, son éclairage et son animation de mise en route. Avec ‹Automatique, selon le vaisseau›, Starled suit celui que tu pilotes. Clique sur une marque pour la voir ou changer ses couleurs : tous les effets qui utilisent une couleur de constructeur suivent.

## Test

{{image:test}}

Un faux vaisseau, pour tout essayer sans le jeu. Monte à bord, mets en marche, puis déclenche impacts, missiles ou quantum. ‹Jouer une scène complète› enchaîne tout. Tant que tu es sur cette page, le vrai jeu est ignoré.

## Joysticks

{{image:joysticks}}

- **LED des joysticks** : l'état de chaque base. C'est là qu'il faut regarder si l'une reste éteinte.
- **Configuration d'usine** : ‹Remettre les joysticks d’usine› rend les LED à Thrustmaster. Tes effets sont gardés. Fais-le hors d'une partie : les joysticks redémarrent un instant.
- **Joystick unique** (bêta, Linux) : réunit tes appareils en un seul, qui survit aux changements de port USB. Tu réassignes tes commandes une fois.

## Réglages

{{image:settings}}

- ‹Boutons suivis› : ta gâchette, l'autodestruction et quatre boutons à toi.
- ‹Liaison avec Star Citizen› : la phrase secrète.
- ‹Luminosité› et ‹Teintes des LED› : monte les teintes si les couleurs pastel paraissent blanches sur tes joysticks.
- ‹Dossier du jeu› : le dossier LIVE, qui sert à savoir quand ton vaisseau est détruit.
- ‹Sauvegarde› : exporter tout dans un fichier, ou le reprendre.
- ‹Voir le journal› et ‹Copier le rapport› : voir {{lien:help}}.`]],

["signals", ["Game-signals", "Everything the game reports", `These names appear in ‹Quand›, in conditions and in the *Game* blocks.

{{signaux}}

Some of these are worked out by Starled, because the game does not announce them: weapon fire (from your trigger), self-destruct (from the button you teach it) and the destruction of your ship (from \`Game.log\`).`],
 ["Ce-que-le-jeu-annonce", "Tout ce que le jeu annonce", `Ces noms apparaissent dans ‹Quand›, dans les conditions et dans les blocs *Jeu*.

{{signaux}}

Certains sont déduits par Starled, car le jeu ne les annonce pas : le tir (d'après ta gâchette), l'autodestruction (d'après le bouton que tu lui apprends) et la destruction de ton vaisseau (d'après \`Game.log\`).`]],

["help", ["Troubleshooting", "Troubleshooting", `## The LEDs stay dark

1. Open ‹Joysticks›. Each base should say that Starled drives it.
2. If it says access must be allowed (Linux), click *Allow*, then unplug and replug the joystick.
3. If you used ‹Remettre les joysticks d’usine›, take the LEDs back on the same page.
4. Check ‹Luminosité› in ‹Réglages›.

## The LEDs light up, but do not follow the game

1. Look at the status at the top of the window.
2. Check that telemetry is on in the game, then paste the passphrase again in ‹Réglages›.
3. Nothing happens in a menu or on foot? That is normal for most effects: get into a ship.
4. Is ‹Tester en continu› still running, or are you on the ‹Test› page? Both hide the game.

## Weapon fire does nothing

Teach Starled your trigger: ‹Réglages›, ‹Tir› line. The weapon must also be ready: no shots in an armistice zone or when it overheats.

## An effect does not show

- Is it ticked in the list?
- Are its conditions true? See {{lien:conditions}}.
- Another effect may cover it. Raise its ‹Priorité›.

## A blueprint does nothing

1. Run ‹Tester en continu› and follow the values from left to right. The first one that does not move is the culprit.
2. Does the script end with ‹Allumer›, ‹Animer› or ‹Jouer une fois›? Without one of them, no LED lights up.
3. ‹Jouer une fois› needs a white wire; ‹Allumer› needs a red one or none.
4. Click a *Game* block to force its value and test the rest.
5. *Actions are going round in circles*: add an ‹Attendre› block to the loop.

## Starled crashed or froze

It restarts what stopped and shows a message. To help us fix it:

1. ‹Réglages›, then ‹Copier le rapport›.
2. Paste it into a [new issue](https://github.com/Artyrix/Starled/issues/new) and say what you were doing.

The report holds the last lines of the log, without your user name or passphrase. The full log is on your PC only: ‹Voir le journal›.

## Colors remain after quitting

Unplug the joystick and plug it back in: colors are not stored in it.`],
 ["Depannage", "Dépannage", `## Les LED restent éteintes

1. Ouvre ‹Joysticks›. Chaque base doit indiquer que Starled la pilote.
2. Si elle dit que l'accès doit être autorisé (Linux), clique sur *Autoriser*, puis débranche et rebranche le joystick.
3. Si tu as utilisé ‹Remettre les joysticks d’usine›, reprends les LED sur la même page.
4. Regarde ‹Luminosité› dans ‹Réglages›.

## Les LED s'allument, mais ne suivent pas le jeu

1. Regarde l'état en haut de la fenêtre.
2. Vérifie que la télémétrie est active dans le jeu, puis recolle la phrase secrète dans ‹Réglages›.
3. Rien dans un menu ou à pied ? C'est normal pour la plupart des effets : monte dans un vaisseau.
4. ‹Tester en continu› tourne encore, ou tu es sur la page ‹Test› ? Les deux cachent le jeu.

## Le tir ne fait rien

Apprends ta gâchette à Starled : ‹Réglages›, ligne ‹Tir›. L'arme doit aussi être prête : pas de tir en zone d'armistice ni en surchauffe.

## Un effet ne se voit pas

- Est-il coché dans la liste ?
- Ses conditions sont-elles vraies ? Vois {{lien:conditions}}.
- Un autre effet peut le couvrir. Monte sa ‹Priorité›.

## Un blueprint ne fait rien

1. Lance ‹Tester en continu› et suis les valeurs de gauche à droite. La première qui ne bouge pas est la coupable.
2. Le script finit-il par ‹Allumer›, ‹Animer› ou ‹Jouer une fois› ? Sans l'un d'eux, aucune LED ne s'allume.
3. ‹Jouer une fois› veut un fil blanc ; ‹Allumer› en veut un rouge, ou aucun.
4. Clique sur un bloc *Jeu* pour lui imposer une valeur et tester le reste.
5. *Des actions tournent en rond* : ajoute un bloc ‹Attendre› dans la boucle.

## Starled a planté ou s'est figé

Il relance ce qui s'est arrêté et affiche un message. Pour nous aider à corriger :

1. ‹Réglages›, puis ‹Copier le rapport›.
2. Colle-le dans un [nouveau ticket](https://github.com/Artyrix/Starled/issues/new) et dis ce que tu faisais.

Le rapport contient les dernières lignes du journal, sans ton nom d'utilisateur ni ta phrase secrète. Le journal complet reste sur ton PC : ‹Voir le journal›.

## Des couleurs restent après avoir quitté

Débranche le joystick et rebranche-le : elles ne sont pas gardées dedans.`]],

["snake", ["The-Snake", "The Snake?!", `*What if you could play Snake on your joysticks?*

![](images/snake.gif)

**This is a proof of concept.** Nobody needs Snake in a cockpit. But if blocks and wires can run a whole game, with a board, rules, a score and a game over, they can certainly run the lighting you have in mind.

Starled contains nothing made for it. No hidden game, no code: the blueprint is all there is. 166 blocks, 18 of which are comments.

## Get it

**[⬇ The-Snake.led](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake.led)** (right-click, *Save link as…*) · [version française](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake-FR.led)

1. You need Starled **0.11.0** or later: the snake lives in the new list blocks. If [the latest version](https://github.com/Artyrix/Starled/releases/latest) is still 0.10.0, this one is on its way.
2. In Starled, open ‹Blueprints› and drop the file on the canvas.
3. Press the left hat of the **right** grip, the one marked 30.

No joystick? Click ‹Lancer› on the *Joystick button* blocks: the game runs just as well on the drawing.

## Play

| Left hat, right grip | |
|---|---|
| Press | new game |
| Left, right | steer |
| Up, down | change row |

White is the head, green the body, red the food. You leave on the right and come back on the left. The snake speeds up as it grows, and the ring turns gold when you beat your record.

> The game still receives these buttons. Play in the menu or on the ground, and untick the blueprint before you fly: it covers your other effects.

## How it works

{{image:snake-idea}}

**The board.** Both bases side by side make 2 rows of 14 cells, numbered from 1 to 28. With two rows, one rule had to change: up and down switch row, then the snake goes on straight.

**The snake is a list** of cell numbers, tail first. This is the whole trick:

| What happens | What the blueprint does |
|---|---|
| Move | ‹Ajouter à une liste› puts the next cell at the end, ‹Retirer d'une liste› takes the first one away |
| Eat | add, but remove nothing: the snake is one cell longer |
| Crash | ‹Lire une liste› says the next cell is already in the list |

**The clock.** ‹Toutes les…› gives the beat. ‹Changer d'échelle› turns the length of the list into a pause, from 0.42 to 0.17 seconds.

**The screen.** The same blocks are worked out again for each LED. ‹Position de la LED› tells it which cell it is, then it asks: am I the head? In the list? The food? Each answer picks a color.

{{image:snake-screen}}

**The dice.** There is no dice block. So the food takes ‹Vacillement›, a light that flickers, multiplies it by a large number and keeps what comes after the decimal point.

The blueprint itself says all this, section by section, in its notes. Open it and scroll down.

## Does it hold up?

Before it was published, robots played 100 games in the real engine: 9,120 steps, compared one by one, LED by LED, with a Snake written separately. Not one difference, and nine full boards.

## Your turn

Change the colors, the speed, the buttons. Then try something else: a reaction game, a stopwatch, a dogfight score. {{lien:recipes}} is a gentler start, and a \`.led\` file is easy to share.`],
 ["Le-Snake", "The Snake?!", `*Et si on jouait à Snake sur les joysticks ?*

![](images/snake.gif)

**C'est une preuve de concept.** Personne n'a besoin d'un Snake dans son cockpit. Mais si des blocs et des fils savent faire tourner un jeu entier, avec un plateau, des règles, un score et un game over, ils sauront faire l'éclairage que tu as en tête.

Starled ne contient rien de prévu pour ça. Pas de jeu caché, pas de code : tout est dans le blueprint. 166 blocs, dont 18 commentaires.

## Le récupérer

**[⬇ The-Snake-FR.led](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake-FR.led)** (clic droit, *Enregistrer la cible du lien sous…*) · [English version](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake.led)

1. Il faut Starled **0.11.0** ou plus récent : le serpent vit dans les nouveaux blocs de liste. Si [la dernière version](https://github.com/Artyrix/Starled/releases/latest) est encore la 0.10.0, elle arrive.
2. Dans Starled, ouvre ‹Blueprints› et lâche le fichier sur le plan.
3. Appuie sur le chapeau gauche de la poignée **droite**, celui marqué 30.

Pas de joystick ? Clique sur ‹Lancer› dans les blocs *Bouton du joystick* : le jeu tourne tout aussi bien sur le dessin.

## Jouer

| Chapeau gauche, poignée droite | |
|---|---|
| Appuyer | nouvelle partie |
| Gauche, droite | diriger |
| Haut, bas | changer de ligne |

Blanc : la tête. Vert : le corps. Rouge : la pomme. On sort à droite, on revient à gauche. Le serpent accélère en grandissant, et l'anneau devient doré quand tu bats ton record.

> Le jeu reçoit toujours ces boutons. Joue dans un menu ou au sol, et décoche le blueprint avant de voler : il couvre tes autres effets.

## Comment ça marche

{{image:snake-idea}}

**Le plateau.** Les deux bases côte à côte font 2 lignes de 14 cases, numérotées de 1 à 28. Avec deux lignes, il a fallu changer une règle : haut et bas changent de ligne, puis le serpent continue tout droit.

**Le serpent est une liste** de numéros de cases, la queue d'abord. Toute l'astuce est là :

| Ce qui arrive | Ce que fait le blueprint |
|---|---|
| Avancer | ‹Ajouter à une liste› met la case suivante à la fin, ‹Retirer d'une liste› enlève la première |
| Manger | ajouter, sans rien retirer : le serpent a une case de plus |
| Se cogner | ‹Lire une liste› dit que la case suivante est déjà dans la liste |

**L'horloge.** ‹Toutes les…› donne le rythme. ‹Changer d'échelle› transforme la longueur de la liste en pause, de 0,42 à 0,17 seconde.

**L'écran.** Les mêmes blocs sont recalculés pour chaque LED. ‹Position de la LED› lui dit quelle case elle est, puis elle se demande : suis-je la tête ? Dans la liste ? La pomme ? Chaque réponse choisit une couleur.

{{image:snake-screen}}

**Le dé.** Il n'y a pas de bloc « dé ». Alors la pomme prend ‹Vacillement›, une lumière qui tremble, la multiplie par un grand nombre et garde ce qu'il y a après la virgule.

Le blueprint lui-même raconte tout ça, section par section, dans ses notes. Ouvre-le et descends.

## Est-ce que ça tient ?

Avant de le publier, des robots ont joué 100 parties dans le vrai moteur : 9 120 pas, comparés un par un, LED par LED, à un Snake écrit à part. Pas une différence, et neuf plateaux remplis.

## À toi

Change les couleurs, la vitesse, les boutons. Puis essaie autre chose : un jeu de réflexes, un chronomètre, un score de dogfight. {{lien:recipes}} est un départ plus doux, et un fichier \`.led\` se partage facilement.`]],
];

/* Présentation des familles de blocs. */
export const FAMILLES = {
  "Évènements": ["Blocks-Events", "Blocs-Evenements", "Where scripts start. They send **actions** (white wires) when something happens. The *Fire* button on each one lets you start it by hand.", "Là où commencent les scripts. Ils envoient des **actions** (fils blancs) quand quelque chose arrive. Leur bouton *Lancer* permet de les faire partir à la main."],
  "Joystick": ["Blocks-Joystick", "Blocs-Joystick", "What your hands do: buttons, stick, sliders, hat, rotary selector. Starled only listens, the game still receives everything.", "Ce que font tes mains : boutons, manche, curseurs, chapeau, sélecteur à crans. Starled ne fait qu'écouter, le jeu reçoit toujours tout."],
  "Jeu": ["Blocks-Game", "Blocs-Jeu", "What the game says right now. Select one while testing to force its value.", "Ce que dit le jeu en ce moment. Choisis-en un pendant un test pour lui imposer une valeur."],
  "Logique": ["Blocks-Logic", "Blocs-Logique", "To combine conditions and choose between two values.", "Pour combiner des conditions et choisir entre deux valeurs."],
  "Déroulé": ["Blocks-Flow", "Blocs-Deroule", "To guide actions: choose, wait, repeat, count.", "Pour guider les actions : choisir, attendre, répéter, compter."],
  "Listes": ["Blocks-Lists", "Blocs-Listes", "To choose among several values, or remember a series of them. A place is counted from 1.", "Pour choisir entre plusieurs valeurs, ou en retenir toute une série. Les places se comptent à partir de 1."],
  "Nombres": ["Blocks-Numbers", "Blocs-Nombres", "To transform values before sending them to a color or a speed.", "Pour transformer des valeurs avant de les envoyer à une couleur ou une vitesse."],
  "Temps": ["Blocks-Time", "Blocs-Temps", "What moves by itself: this is where animation comes from.", "Ce qui bouge tout seul : c'est de là que vient l'animation."],
  "Couleurs": ["Blocks-Colors", "Blocs-Couleurs", "To make a color. Everything here goes to the yellow input of an LED block.", "Pour fabriquer une couleur. Tout ce qui est ici va vers l'entrée jaune d'un bloc LED."],
  "LED": ["Blocks-LEDs", "Blocs-LED", "Where scripts end: what the joysticks actually show.", "Là où finissent les scripts : ce que montrent vraiment les joysticks."],
  "Divers": ["Blocks-Misc", "Blocs-Divers", "The rest.", "Le reste."],
};
