"""Écrit « The Snake?! », un Snake en blueprint, dans docs/wiki/files. Usage : python3 docs/the-snake.py en|fr sortie.led"""
import json,sys
FR=sys.argv[1]=='fr'
X=lambda en,fr:fr if FR else en
N=[];L=[];S=[0,{}];COL={};CW=300
H={'lire':125,'calcul':115,'fonction':95,'compare':115,'branche':85,'mettre':115,'ajouter':165,'bouton':145,'led':170,'allumer':175,'jouer':385,'chaque':85,'plage':165,'onde':115,'bruit':95,'choisir':115,'choisir_c':115,'et':115,'ou':115,'non':65,'front':85,'teinte':115,'intensite':90,'chrono':65,'l_ajoute':150,'l_retire':140,'l_lit':150}
haut=lambda t,e:H.get(t) or 62+17*sum(max(1,-(-len(l)//29)) for l in e['texte'].split('\n'))
def b(t,_col=None,**e):
    i=len(N)+1;p={};c=-1
    for k,v in e.items():
        k=k.rstrip('_')
        if isinstance(v,tuple): L.append({"de":list(v),"a":[i,k]});c=max(c,COL[v[0]])
        else: p[k]=v
    c=c+1 if _col is None else _col
    if t!='note' and c==0:c=1
    y=S[1].get(c,S[0]);S[1][c]=y+haut(t,e)+24;COL[i]=c
    N.append({"id":i,"t":t,"x":c*CW,"y":y,"p":p});return i
def note(t,c=0):assert len(t)<=400,(len(t),t);b('note',c,texte=t)
def section(*t):
    S[0]=max([S[0],*S[1].values()])+80;S[1]={}
    for x in t:note(x)
V=lambda i:(i,'r')
var=lambda n,col=1:V(b('lire',col,var=n,min=0,max=30))
op=lambda o,x,y:V(b('calcul',a=x,b=y,op=o))
fn=lambda o,x:V(b('fonction',a=x,op=o))
cmp_=lambda o,x,y:V(b('compare',a=x,b=y,op=o))
si=lambda c,x,y:V(b('choisir',**{'si':c,'a':x,'b':y}))
coul=lambda c,x,y:V(b('choisir_c',**{'si':c,'a':x,'b':y}))
et=lambda x,y:V(b('et',a=x,b=y))
ou=lambda x,y:V(b('ou',a=x,b=y))
non=lambda x,c=None:V(b('non',c,a=x))
def fil(de,vers,e='go'):L.append({"de":list(de),"a":[vers,e]})
def chaine(dep,*actes):
    for i in actes:fil(dep,i);dep=(i,'go')
    return dep
met=lambda n,v,c=None:b('mettre',c,var=n,v=v)
SERP=X('snake','serpent')
ON,XX,YY,LEFT,TURN,DID,NOW,CELL,FOOD,BEST=[X(*n) for n in(('playing','en jeu'),('head x','tete x'),('head y','tete y'),('left','gauche'),('want row','veut ligne'),('changed row','a change ligne'),('row now','ligne ici'),('next cell','case suivante'),('food','pomme'),('best','record'))]
ajoute=lambda v,c=None:b('l_ajoute',c,liste=SERP,v=v)
def contient(x,c=None):return(b('l_lit',c,liste=SERP,x=x),'la')

note(X("THE SNAKE?!\n\nA complete Snake game made only of Starled blocks. No code, no trick in the app: this file is all there is.\n\nIt is a proof of concept. Read it section by section, from top to bottom: each one has its explanation on the left.",
 "THE SNAKE?!\n\nUn jeu de Snake complet, fait seulement avec des blocs de Starled. Pas de code, pas d'astuce dans l'application : tout est dans ce fichier.\n\nC'est une preuve de concept. Lis-le section par section, de haut en bas : chacune a son explication à gauche."))
note(X("HOW TO PLAY\n\nUse the left hat on the RIGHT grip, the one marked 30.\n- press it: new game\n- left, right: steer\n- up, down: change row\n\nThe game still receives these buttons: play on the ground or in the menu, not in a dogfight.",
 "COMMENT JOUER\n\nPrends le chapeau de gauche sur la poignée DROITE, celui marqué 30.\n- appuie dessus : nouvelle partie\n- gauche, droite : diriger\n- haut, bas : changer de ligne\n\nLe jeu reçoit toujours ces boutons : joue au sol ou dans un menu, pas en plein combat."),1)
note(X("THE BOARD\n\nBoth bases side by side make 2 rows of 14 cells: 4 buttons and 3 ring LEDs per row on each stick. Every cell has a number.\n\nTop row: 1 to 14. Bottom row: 15 to 28.\nLeave on the right, come back on the left.",
 "LE PLATEAU\n\nLes deux bases côte à côte font 2 lignes de 14 cases : 4 boutons et 3 LED d'anneau par ligne sur chaque joystick. Chaque case a un numéro.\n\nLigne du haut : 1 à 14. Ligne du bas : 15 à 28.\nOn sort à droite, on revient à gauche."),2)
note(X("THE IDEA\n\nThe snake is a LIST of cell numbers, tail first, head last.\n\nTo move: add the next cell at the end, remove the first one.\nTo grow: add, but remove nothing.\nTo lose: the next cell is already in the list.\n\nThat is the whole game.",
 "L'IDÉE\n\nLe serpent est une LISTE de numéros de cases, la queue d'abord, la tête à la fin.\n\nPour avancer : ajouter la case suivante à la fin, retirer la première.\nPour grandir : ajouter, sans rien retirer.\nPour perdre : la case suivante est déjà dans la liste.\n\nTout le jeu est là."),3)

section(X("1. THE CONTROLS\n\nOne block per direction of the hat, top to bottom: left, right, up, down. Click one to teach it another button.",
 "1. LES COMMANDES\n\nUn bloc par direction du chapeau, de haut en bas : gauche, droite, haut, bas. Clique dessus pour lui apprendre un autre bouton."),
 X("Nothing moves here: a button only writes down what you want, and section 3 obeys on its next step.\n\nLeft and right only count during a change of row. Otherwise the snake would turn back into itself.",
 "Rien ne bouge ici : un bouton note seulement ce que tu veux, et la section 3 obéit à son prochain pas.\n\nGauche et droite ne comptent que pendant un changement de ligne. Sinon le serpent ferait demi-tour sur lui-même."))
bg,bd,bh,bb=[b('bouton',1,b=['droite',n]) for n in(31,33,32,34)]
libre=ou(var(TURN,2),var(DID,2));y=var(YY,2);enbas=non(y)
for bt,c,(n,v) in((bg,libre,(LEFT,1)),(bd,libre,(LEFT,0)),(bh,y,(TURN,1)),(bb,enbas,(TURN,1))):
    q=b('branche',4,si=c);fil((bt,'go'),q);chaine((q,'vrai'),met(n,v,5))

section(X("2. NEW GAME\n\nPressing the hat (button 30) runs this chain from left to right.\n\nIt empties the list, then adds cells 2, 3 and 4: a snake of three, heading right. Then it resets every variable.",
 "2. NOUVELLE PARTIE\n\nAppuyer sur le chapeau (bouton 30) déroule cette chaîne de gauche à droite.\n\nElle vide la liste, puis ajoute les cases 2, 3 et 4 : un serpent de trois cases, vers la droite. Ensuite elle remet chaque variable à zéro."))
go=b('bouton',1,b=['droite',30])
chaine((go,'go'),b('l_retire',2,liste=SERP,ou='tout'),ajoute(2,3),ajoute(3,4),ajoute(4,5),*[met(n,v,2+k%4) for k,(n,v) in enumerate([(XX,3),(YY,0),(LEFT,0),(TURN,0),(DID,0),(FOOD,0),(ON,1)])])

section(X("3. ONE STEP\n\nThe heart of the game: a metronome. The longer the snake, the shorter the pause, from 0.42 s down to 0.17 s.",
 "3. UN PAS\n\nLe cœur du jeu : un métronome. Plus le serpent est long, plus la pause est courte, de 0,42 s à 0,17 s."),
 X("First it decides whether this step changes row. Never twice in a row: with two rows, that would be a U-turn.\n\nThen it works out the next cell: one column further, or the same column on the other row.\n\nThe remainder of a division by 14 brings column 14 back to 0.",
 "D'abord, il décide si ce pas change de ligne. Jamais deux fois de suite : avec deux lignes, ce serait un demi-tour.\n\nPuis il calcule la case suivante : une colonne plus loin, ou la même colonne sur l'autre ligne.\n\nLe reste d'une division par 14 ramène la colonne 14 à 0."))
taille=(b('l_lit',1,liste=SERP),'n')
pas=b('chaque',3,si=var(ON,2),s=V(b('plage',2,a=taille,a0=3,a1=28,b0=.42,b1=.17)))
f=met(NOW,et(var(TURN),non(var(DID))),4)
suite=chaine((pas,'go'),f,met(DID,var(NOW,4),5),met(TURN,0,6))
ici=var(NOW,5)
sens=si(var(LEFT,5),-1,1)
nx=si(ici,var(XX,5),op('%',op('+',var(XX,5),sens),14));ny=fn('abs',op('-',var(YY,5),ici))
m1=met(XX,nx);m2=met(YY,ny,COL[m1]);m3=met(CELL,op('+',op('+',var(XX,COL[m1]+1),1),op('*',var(YY,COL[m1]+1),14)))
# y se calcule avec la ligne d'avant : il passe en premier, x ne dépend pas de lui.
suite=chaine(suite,m2,m1,m3)

section(X("4. EAT, OR MOVE ON\n\nIs the next cell the food?\n\nYes: the food disappears, and the tail stays. That is all it takes to grow.\n\nNo: remove the first number of the list. The tail moves on.",
 "4. MANGER OU AVANCER\n\nLa case suivante est-elle la pomme ?\n\nOui : la pomme disparaît et la queue reste. Il n'en faut pas plus pour grandir.\n\nNon : on retire le premier nombre de la liste. La queue avance."))
B=b('branche',3,si=cmp_('=',var(CELL),var(FOOD)));fil(suite,B)
mange=met(FOOD,0,4);fil((B,'vrai'),mange)
miam=b('jouer',5,anim='flash',zones=['pouce'],s=.35,ordre=3,c1='#ffffff');fil((mange,'go'),miam)
q=b('l_retire',4,liste=SERP,ou='debut');fil((B,'faux'),q)

section(X("5. CRASH, OR HEAD\n\n“Contains” looks for the next cell in the list.\n\nFound: the snake bites itself. The game stops, with an explosion.\n\nNot found: the cell joins the end of the list. It is the new head.",
 "5. CHOC, OU TÊTE\n\n« Contient » cherche la case suivante dans la liste.\n\nTrouvée : le serpent se mord. La partie s'arrête, avec une explosion.\n\nPas trouvée : la case rejoint la fin de la liste. C'est la nouvelle tête."),
 X("28 cells: the board is full. You win, and I would like to see that.","28 cases : le plateau est plein. Tu as gagné, et je demande à voir ça."))
c=var(CELL)
C=b('branche',3,si=contient(c,2))
fil((mange,'go'),C);fil((q,'go'),C)
def fin(de,anim,c1,c2,c3,s,col):
    r=met(BEST,op('max',var(BEST,col-2),(b('l_lit',col-2,liste=SERP),'n')),col);o=met(ON,0,col+1)
    chaine(de,r,o);j=b('jouer',col+2,anim=anim,s=s,ordre=2,c1=c1,c2=c2,c3=c3);fil((o,'go'),j);fil((go,'go'),j,'stop')
fin((C,'vrai'),'explosion','#ffffff','#ff4000','#400000',1,6)
fil((C,'faux'),ajoute(c,4))
plein=b('front',2,si=cmp_('>',(b('l_lit',1,liste=SERP),'n'),27.5))
fin((plein,'go'),'embrasement','#40ff40','#ffffff','#ffd000',3,6)

section(X("6. THE FOOD\n\nWhile there is none, draw a cell fifty times per second until a free one comes out.",
 "6. LA POMME\n\nTant qu'il n'y en a pas, tirer une case cinquante fois par seconde, jusqu'à en trouver une libre."),
 X("Starled has no dice block. So we take a flickering light, multiply it by a large number and keep only what is after the decimal point: nobody can guess it.",
 "Starled n'a pas de bloc « dé ». Alors on prend une lumière qui vacille, on la multiplie par un grand nombre et on garde ce qu'il y a après la virgule : impossible à deviner."))
cherche=b('chaque',4,si=et(var(ON),cmp_('<',var(FOOD),.5)),s=.02)
de=op('+',fn('bas',op('*',fn('fract',op('*',V(b('bruit',1,hz=23,led=0)),997)),28)),1)
CAND=X('draw','tirage');t=met(CAND,de);fil((cherche,'go'),t)
cv=var(CAND,COL[t]-1);D=b('branche',COL[t]+1,si=contient(cv));fil((t,'go'),D)
chaine((D,'faux'),met(FOOD,cv,COL[D]+1))

section(X("7. THE SCREEN\n\nEverything here is worked out again for each of the 40 LEDs, on every image.\n\nEach LED asks: which cell am I? Its column comes from its position, left to right, plus 7 on the right stick.",
 "7. L'ÉCRAN\n\nTout ici est recalculé pour chacune des 40 LED, à chaque image.\n\nChaque LED se demande : quelle case suis-je ? Sa colonne vient de sa position, de gauche à droite, plus 7 sur le joystick droit."),
 X("Then, in order: am I the head? White. The tail? Dark green. In the list? Green. The food? Beating red. Otherwise a deep blue.\n\nWithout a game, a slow rainbow runs across both sticks.",
 "Puis, dans l'ordre : suis-je la tête ? Blanc. La queue ? Vert sombre. Dans la liste ? Vert. La pomme ? Rouge qui bat. Sinon, un bleu nuit.\n\nSans partie, un arc-en-ciel lent traverse les deux joysticks."))
led=b('led',1)
col=op('+',fn('arrondi',op('*',(led,'x'),6)),op('*',(led,'d'),7));lig=cmp_('>',(led,'y'),.8)
case=op('+',op('+',col,1),op('*',lig,14))
r=COL[case[0]]
lu=b('l_lit',r+1,liste=SERP,i=1,x=case)
eclat=V(b('intensite',r+1,c='#ff0000',k=V(b('plage',r,a=V(b('onde',r-1,hz=2)),a0=0,a1=1,b0=.4,b1=1))))
im=coul(cmp_('=',case,var(FOOD,r)),eclat,'#000820')
im=coul((lu,'la'),'#00d020',im)
im=coul(cmp_('=',case,(lu,'r')),'#005010',im)
tete=(b('l_lit',r+3,liste=SERP,i=(b('l_lit',r+2,liste=SERP),'n')),'r')
im=coul(cmp_('=',case,tete),'#ffffff',im)
on=var(ON,1);repos=cmp_('>',V(b('chrono',si=non(on))),3)
arc=V(b('teinte',a_=0,h=op('-',op('/',col,14),V(b('onde',3,hz=.12,forme='monte'))),s=1,v=.45))
im=coul(repos,arc,im)
b('allumer',si=1,c=im,o=1,zones=['boutons_gauche','boutons_droite','led:4','led:5','led:11','led:12','led:13','led:15'],ordre=0)

section(X("8. THE SCORE\n\nThumb, logo and the two sides of the ring go from blue to red as the snake grows, and turn gold once you beat your best game.\n\nBetween games they breathe: come on, one more.",
 "8. LE SCORE\n\nLe pouce, le logo et les deux côtés de l'anneau passent du bleu au rouge à mesure que le serpent grandit, et deviennent dorés quand tu bats ton record.\n\nEntre deux parties, ils respirent : allez, une dernière."))
nb=(b('l_lit',1,liste=SERP),'n');best=var(BEST,1)
bat=et(cmp_('>',best,.5),cmp_('>',nb,best))
k=si(var(ON,3),.6,V(b('onde',3,hz=.4)))
sc=coul(bat,V(b('intensite',c='#ffb000',k=k)),V(b('teinte',h=V(b('plage',3,a=nb,a0=3,a1=28,b0=.6,b1=0)),s=1,v=k)))
b('allumer',si=1,c=sc,o=1,zones=['pouce','logo','led:6','led:14'],ordre=0)
S[1][COL[len(N)]+1]=S[0]
S[0]=max(S[1].values())
S[1]={}
note(X("YOUR TURN\n\nTry changing something: the colors in section 7, the speeds in section 3, the buttons in section 1. “Test continuously” is not needed: the game runs as soon as the blueprint is on.\n\nSwitch it off before you fly: it covers your other effects.",
 "À TOI\n\nEssaie de changer quelque chose : les couleurs en section 7, les vitesses en section 3, les boutons en section 1. Pas besoin de « Tester en continu » : le jeu tourne dès que le blueprint est coché.\n\nDécoche-le avant de voler : il couvre tes autres effets."))
for n in N:
    if n['t']=='teinte':n['p'].pop('a',None)
json.dump({"starled_blueprint":1,"blueprint":{"id":"modele","nom":"The Snake?!","actif":True,"priorite":100,"noeuds":N,"liens":L},"animations":[]},open(sys.argv[2],'w'),ensure_ascii=False,indent=1)
print(sys.argv[1],len(N),'blocs dont',sum(n['t']=='note' for n in N),'notes,',len(L),'fils')
