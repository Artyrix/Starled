/* Éditeur de blueprints. Le moteur (src/blueprint.rs) décrit les blocs ; ici on les dessine et on les relie. */
const FAM={'Évènements':'#e0564c','Joystick':'#ef8d4a','Jeu':'#4aa8e8','Logique':'#b07ff0','Déroulé':'#c3ccd2','Listes':'#a9c23f','Nombres':'#6fc552','Temps':'#3fc4b4','Couleurs':'#e8b23c','LED':'#f07fb4','Divers':'#7d93a1'};
const MEMOIRE=['repeter','bascule','jouer','lire','rang','l_retire'],classe=t=>t=='c'?'c3':t;
let bp=null,bpSeul=true,bpForces={},bpSel=new Set(),bpFil=null,bpVue={},bpPresse=null,bpEls={},bpJeu=null;
const genreDe=t=>C.genres.find(g=>g.id==t),nd=i=>bp.noeuds.find(n=>n.id==i);
const vaut=(n,k)=>{if(k in n.p)return n.p[k];const g=genreDe(n.t),d=(g.reglages.find(r=>r[0]==k)||g.entrees.find(r=>r[0]==k))[3];return k=='zones'?JSON.parse(d):d};
const compat=(a,b)=>a==b||(a=='b'&&b=='n')||(a=='n'&&b=='b');
const vueDe=()=>bpVue[bp.id]||={x:40,y:70,z:1};
const bpLibre=n=>{n=n.slice(0,34);let x=n,i=2;while(cfg.blueprints.some(b=>b.nom==x))x=n+' '+i++;return x};

/* ---------- Lien avec l'outil ---------- */
const bpSuivre=()=>{if(bp)poster('/suivre',{id:bp.id,seul:enTest||bpSeul&&Date.now()-actif<90000,test:enTest,forces:bpForces}).catch(()=>{})};
function bpQuitter(){apprBp=apprAxe=null;bpForces={};poster('/suivre',null).catch(()=>{})}
const bpLancer=async(n,s)=>{await garder();await poster('/suivre',{id:bp.id,seul:enTest||bpSeul,test:enTest,forces:bpForces});poster('/lancer',[bp.id,[n.id,s]])};
function bpRetrouver(){bp=cfg.blueprints.find(b=>bp&&b.id==bp.id)||cfg.blueprints[0]||null;bpFil=null;bpSel=new Set(bp?bp.noeuds.filter(n=>bpSel.has(n.id)).map(n=>n.id):[])}
function bpChange(){enreg();bpDessine()}

/* ---------- Page ---------- */
function bpOuvrir(){cfg.blueprints||=[];if(!cfg.blueprints.includes(bp))bpRetrouver();const neuf=bp&&!bpVue[bp.id];bpListe();bpDessine();bpBarre();bpInfo();if(neuf)bpCadrer();bpSuivre()}
function bpChoisir(b){apprBp=apprAxe=null;bp=b;bpSel.clear();bpFil=null;bpForces={};if(b&&!b.actif&&!F.relie)bpSeul=true;bpOuvrir()}
function bpListe(){$('bps').replaceChildren(...cfg.blueprints.map(b=>el('div',{className:'r'+(b==bp?' sel':'')+(b.actif?'':' off'),tabIndex:0,onclick(){bpChoisir(b);bpTiroir(false)},onkeydown(e){if(e.key=='Enter'){bpChoisir(b);bpTiroir(false)}}},
   el('input',{type:'checkbox',checked:b.actif,ariaLabel:'Activer '+b.nom,onclick(e){e.stopPropagation();b.actif=e.target.checked;enreg();bpListe()}}),el('span',{textContent:b.nom,title:b.nom}))))}
/* La liste, rangée derrière un bouton : la place va au plan et aux joysticks. */
function bpTiroir(oui){$('bptiroir').hidden=!oui;$('bpouvre')?.classList.toggle('on',oui)}
function bpCreer(b){b=clone(b);b.id=neufId();b.nom=bpLibre(T(b.nom));b.actif=true;if(cfg.blueprints.length>=60)return;cfg.blueprints.push(b);enreg();bpChoisir(b)}
const bpVide=()=>({nom:'Mon blueprint',priorite:80,noeuds:[],liens:[]});
function bpBarre(){const B=$('bpbarre'),ouvre=el('button',{id:'bpouvre',textContent:'Mes blueprints ▾',onclick(){bpTiroir($('bptiroir').hidden)}});if(!bp){B.replaceChildren(ouvre);return}
  B.replaceChildren(ouvre,el('input',{type:'text',value:bp.nom,maxLength:40,ariaLabel:'Nom du blueprint',oninput(e){bp.nom=e.target.value;enreg();bpListe()}}),
   el('button',{textContent:'Ajouter un bloc',className:'on',onclick(e){const r=$('toile').getBoundingClientRect(),b=e.target.getBoundingClientRect();bpMenu(b.left,b.bottom+6,bpPoint(r.left+r.width/2-80,r.top+r.height/2-60))}}),
   boutonTest(),
   el('button',{textContent:'Tout voir',title:'Touche F',onclick:bpCadrer}),
   el('button',{textContent:'Relancer',title:'Oublie les variables, attentes et répétitions',onclick(){poster('/lancer',[bp.id,null])}}))}
function bpInfo(){const I=$('bpinfo');if(!bp){I.replaceChildren();return}
  const u=bpSel.size==1?nd([...bpSel][0]):null,g=u&&genreDe(u.t),h=[];
  h.push(el('label',{className:'l',title:'Éteint les autres effets pour ne voir que ce blueprint'},el('input',{type:'checkbox',checked:enTest||bpSeul,disabled:enTest,onchange(e){bpSeul=e.target.checked;bpSuivre()}}),'Voir seulement ce blueprint'));
  h.push(el('div',{},el('div',{className:'l',textContent:'Priorité face aux effets',style:'color:var(--g);margin-bottom:4px'}),curseur(bp.priorite,0,100,1,v=>v,v=>bp.priorite=v)));
  if(g){h.push(tit(g.nom),el('p',{textContent:g.aide}),el('p',{className:'gex',textContent:'Exemple : '+T(EXEMPLES[g.id])}));
    if(g.famille=='Jeu'||u.t=='axe'){const f=bpForces[u.id],pose=v=>{v==null?delete bpForces[u.id]:bpForces[u.id]=v;bpSuivre();bpInfo();$('noeuds').querySelector(`[data-id="${u.id}"]`)?.classList.toggle('force',v!=null)};
      h.push(el('p',{textContent:enTest?'Pendant le test, cette valeur bouge toute seule. Tu peux la fixer :':u.t=='axe'?'Pour essayer sans bouger le joystick :':'Pour essayer sans le jeu :'}));
      const nb=['valeur','mesure','axe'].includes(u.t);
      h.push(el('div',{className:'l'},el('button',{textContent:'Vraie valeur',className:'z'+(f==null?' on':''),onclick(){pose(null)}}),
        ...(nb?[el('button',{textContent:'Imposer',className:'z'+(f!=null?' on':''),onclick(){pose(f??.5)}})]:[[1,'Vrai'],[0,'Faux']].map(([v,t])=>el('button',{textContent:t,className:'z'+(f===v?' on':''),onclick(){pose(v)}})))));
      if(nb&&f!=null){const o=el('output',{textContent:f.toFixed(2).replace('.',VIRG),style:'width:40px'});h.push(el('div',{className:'cur'},el('input',{type:'range',min:0,max:u.t=='mesure'?15:1,step:.01,value:f,ariaLabel:'Valeur imposée',oninput(e){bpForces[u.id]=+e.target.value;o.textContent=(+e.target.value).toFixed(2).replace('.',VIRG);bpSuivre()}}),o))}}}
  else if(bpSel.size>1)h.push(el('p',{textContent:bpSel.size+' blocs choisis.'}));
  if(bpSel.size)h.push(el('div',{className:'l'},el('button',{textContent:'Dupliquer',className:'z',title:'Ctrl+D',onclick(){bpCopier();bpColler()}}),el('button',{textContent:'Supprimer',className:'z',title:'Suppr',onclick:bpEffacer})));
  h.push(el('div',{id:'bpvars'}));I.replaceChildren(...h);bpVars()}
function bpVars(){const D=$('bpvars'),o=F.bp?.id==bp?.id&&F.bp||{},court=x=>(''+ +x.toFixed(3)).replace('.',VIRG);if(!D)return;
  const v=Object.entries(o.vars||{}).map(([k,x])=>[k,court(x)]),l=Object.entries(o.listes||{}).map(([k,x])=>[k,x.length>12?'… '+x.slice(-12).map(court).join(' · '):x.map(court).join(' · ')||T('vide')]),t=JSON.stringify([v,l]);if(D.dataset.t==t)return;D.dataset.t=t;
  D.replaceChildren(...[['Variables',v,10],['Listes',l,4]].flatMap(([n,x,max])=>x.length?[tit(n),el('dl',{},...x.slice(0,max).flatMap(([k,y])=>[el('dt',{textContent:k}),el('dd',{textContent:y})]))]:[]))}

/* ---------- Dessin ---------- */
function bpDessine(){const N=$('noeuds'),T=$('toile');T.querySelector('.depart')?.remove();bpAide();
  if(!bp){N.replaceChildren();$('fils').replaceChildren();T.append(el('div',{className:'depart'},el('h2',{textContent:'Écris tes propres effets avec des blocs'}),el('p',{textContent:'Un blueprint relie ce qui se passe en jeu à tes LED : un bloc regarde le bouclier, un autre compare, un dernier allume l’anneau.'}),
      el('div',{className:'l',style:'justify-content:center;max-width:600px'},el('button',{className:'on',textContent:'Partir de zéro',onclick(){bpCreer(bpVide())}}),...C.modeles.map(m=>el('button',{textContent:m.nom,onclick(){bpCreer(m)}})))));return}
  $('vars').replaceChildren(...[...new Set(bp.noeuds.filter(n=>genreDe(n.t).reglages.some(r=>r[2]=='var')).map(n=>vaut(n,'var')))].map(v=>el('option',{value:v})));
  bpEls={};N.replaceChildren(...bp.noeuds.map(bpBloc));bpPlace();bpFils();bpFlux()}
function bpPlace(){const v=vueDe();$('monde').style.transform=`translate(${v.x}px,${v.y}px) scale(${v.z})`;const T=$('toile').style;T.setProperty('--pas',20*v.z+'px');T.setProperty('--ox',v.x+'px');T.setProperty('--oy',v.y+'px')}
function bpBloc(n){const g=genreDe(n.t),lie=(e,s)=>bp.liens.some(l=>s?l.de[0]==n.id&&l.de[1]==e:l.a[0]==n.id&&l.a[1]==e);
  const maj=(k,v,re)=>{n.p[k]=v;enreg();if(re)bpDessine()};
  const pin=(p,s)=>el('i',{className:'pin '+classe(p[2])+(lie(p[0],s)?' lie':''),'data-n':n.id,'data-p':p[0],'data-s':s?1:0,'data-t':p[2],title:T(p[1]||(p[2]=='x'?'Action':''))});
  const puce=(k,vide)=>el('button',{className:'puce'+((vaut(n,k)||'')[0]=='@'?' role':'')+(vaut(n,k)?'':' vide'),style:'background:'+(rgb(vaut(n,k))||''),ariaLabel:'Couleur',title:vaut(n,k)?(vaut(n,k)[0]=='@'?nomRole(vaut(n,k))+' du constructeur':vaut(n,k)):'Aucune',onclick(e){const b=e.currentTarget;
      choisir(b,vaut(n,k)||'@base',v=>{maj(k,v);b.style.background=rgb(v);b.classList.remove('vide');b.classList.toggle('role',v[0]=='@')});
      if(vide)document.querySelector('.pop').append(el('button',{textContent:'Aucune couleur',onclick(){document.querySelector('.pop').remove();maj(k,'',1)}}))}});
  const reg=([k,nom,sorte])=>{const v=vaut(n,k),S=(o)=>{const s=choix(v,o,x=>maj(k,x));s.ariaLabel=T(nom||g.nom);return s},sig=x=>S(C.signaux.filter(s=>s[1]==x).map(s=>opt(s[0],s[2])));let c;
    if(sorte.startsWith('signal:'))c=sig(sorte[7]);
    else if(sorte.startsWith('choix:'))c=S(sorte.slice(6).split('|').map(x=>{const i=x[0]=='='?1:x.indexOf('=');return opt(x.slice(0,i),x.slice(i+1))}));
    else if(sorte=='marque')c=S(C.marques.map(m=>opt(m.code,m.nom)));
    else if(sorte=='anim')c=S([...(cfg.animations.length?[el('optgroup',{label:'Mes animations'},...cfg.animations.map(a=>opt('perso:'+a.id,a.nom)))]:[]),el('optgroup',{label:'Prêtes à l’emploi'},...C.anims.map(a=>opt(...a)))]);
    else if(sorte=='effet')c=S([opt('',v&&!nomEffet(v)?'Effet supprimé':'Choisir…'),...choixEffets(bp)]);
    else if(sorte=='couleur')c=puce(k);
    else if(sorte=='zones')c=el('button',{textContent:nomZones(v),title:'Choisir les LED',onclick(e){bpZones(e.currentTarget,n)}});
    else if(sorte=='bouton')c=el('button',{textContent:v?nomBouton(...v)+' '+T('(changer)'):'Apprendre',onclick(e){const b=e.currentTarget;b.textContent=T('Appuie sur le joystick…');b.classList.add('on');apprAxe=null;apprBp=x=>maj(k,x,1)}});
    else if(sorte=='axe')c=el('button',{textContent:v?T(v[0]=='gauche'?'Gauche':'Droite')+' · '+T(AXV[v[1]])+' '+T('(changer)'):'Apprendre',onclick(e){const b=e.currentTarget;b.textContent=T('Bouge l’axe voulu…');b.classList.add('on');apprBp=null;apprAxe={base:{...F.axes},f:x=>maj(k,x,1)}}});
    else if(sorte=='coche')c=el('input',{type:'checkbox',checked:+v>0,onchange(e){maj(k,e.target.checked?1:0)}});
    else if(sorte=='entier')c=el('input',{type:'number',step:1,value:v,oninput(e){maj(k,Math.round(+e.target.value)||0)}});
    else if(sorte=='note'){const h=t=>Math.max(2,t.split('\n').reduce((s,l)=>s+Math.max(1,Math.ceil(l.length/29)),0));c=el('textarea',{value:T(v),rows:h(T(v)),maxLength:400,ariaLabel:'Note',oninput(e){maj(k,e.target.value);c.rows=h(c.value)}})}
    else c=el('input',{type:'text',value:v,maxLength:30,ariaLabel:nom||g.nom,...(sorte=='var'?{list:'vars'}:{}),onchange(e){maj(k,e.target.value.trim()||(sorte=='liste'?'liste':'compteur'),sorte=='var')}});
    return nom?el('label',{},nom,c):c};
  const ent=g.entrees.map(p=>{const f=lie(p[0],0),v=f||p[2]=='x'?null:vaut(n,p[0]);
    return el('div',{className:'pe'},pin(p,0),p[1],...(f||p[2]=='x'?[]:[p[2]=='c'?puce(p[0],p[3]===''):p[2]=='b'?el('input',{type:'checkbox',checked:+v>.5,ariaLabel:p[1]||g.nom,onchange(e){maj(p[0],e.target.checked?1:0)}}):el('input',{type:'number',step:'any',value:+v,ariaLabel:p[1]||g.nom,oninput(e){const x=e.target.valueAsNumber;if(isFinite(x)){maj(p[0],x);if(n.t=='lire')bpRegler(n,x,e.target)}},onchange(e){if(!isFinite(e.target.valueAsNumber))e.target.value=+vaut(n,p[0])}})]))});
  const sor=g.sorties.map(p=>{const va=p[2]=='n'?el('span',{className:'va'}):p[2]=='c'?el('span',{className:'va co'}):null,i=pin(p,1);bpEls[n.id+'.'+p[0]]={va,i,t:p[2]};return el('div',{className:'pso'},...(va?[va]:[]),p[1],i)});
  const premier=['Évènements','Joystick'].includes(g.famille)&&g.sorties.find(s=>s[2]=='x');
  return el('div',{className:'nd'+(bpSel.has(n.id)?' sel':'')+(n.id in bpForces?' force':''),'data-id':n.id,style:`left:${n.x}px;top:${n.y}px;--fa:${FAM[g.famille]}`},
    el('h3',{},g.nom,...(premier?[el('button',{textContent:'Lancer',title:'Faire partir cette action maintenant',onclick(){bpLancer(n,premier[0])}})]:[])),
    ...(g.reglages.length?[el('div',{className:'rg'},...g.reglages.filter(r=>r[2]!='borne').map(reg),...(n.t=='lire'?[bpCurseur(n)]:[]))]:[]),
    ...(ent.length+sor.length?[el('div',{className:'ps'},el('div',{},...ent),el('div',{},...sor))]:[el('div',{style:'height:7px'})]))}
/* Curseur d'une variable. Le même nom posé deux fois est la même variable : tous ses curseurs bougent. */
const memeVar=n=>bp.noeuds.filter(m=>m.t=='lire'&&vaut(m,'var')==vaut(n,'var'));
const suitFil=n=>{const m=memeVar(n).map(x=>x.id);return bp.liens.some(l=>l.a[1]=='v'&&m.includes(l.a[0]))};
function bpRegler(n,x,source){for(const m of memeVar(n)){m.p.v=x;const d=$('noeuds').querySelector(`[data-id="${m.id}"]`);if(!d)continue;
    const g=d.querySelector('.glis'),c=d.querySelector('.pe input');if(g&&g!=source){bpBornes(g,m,x);g.value=x}if(c&&c!=source)c.value=x}enreg()}
const bpBornes=(g,n,x)=>{g.min=Math.min(+vaut(n,'min'),x);g.max=Math.max(+vaut(n,'max'),x)};
function bpCurseur(n){const suit=suitFil(n),a=+vaut(n,'min'),b=+vaut(n,'max'),pas=Math.abs(b-a)>=100?0:Math.abs(b-a)>=10?1:2;
  const borne=(k,t)=>el('input',{type:'number',step:'any',value:+vaut(n,k),title:t,ariaLabel:t,onchange(e){const x=e.target.valueAsNumber;if(isFinite(x)){n.p[k]=x;enreg()}bpDessine()}});
  const g=el('input',{type:'range',className:'glis',step:'any',disabled:suit,ariaLabel:'Valeur',title:suit?'Suit le fil branché sur « Valeur »':'Règle la variable',oninput(){bpRegler(n,+(+g.value).toFixed(pas),g)},onpointerdown(){g.tenu=true},onpointerup(){g.tenu=false},onpointercancel(){g.tenu=false}});
  g.nom=vaut(n,'var');bpBornes(g,n,suit?a:+vaut(n,'v'));g.value=vaut(n,'v');return el('div',{className:'glisse'+(suit?' suit':'')},borne('min','Minimum'),g,borne('max','Maximum'))}
const nomZones=z=>z.length?zonesDe(ledsDe(z),z.includes('touche')).map(x=>x.startsWith('led:')?(Z.b[x.slice(4)]?T('Bouton '+Z.b[x.slice(4)][2]):'LED '+x.slice(4)):T(C.zones.find(c=>c[0]==x)[1])).join(', '):'Aucune LED';
function bpZones(ancre,n){document.querySelector('.pop')?.remove();const P=el('div',{className:'pop',role:'dialog',style:'width:470px'}),cote=vaut(n,'cote');
  const rendre=()=>{const z=vaut(n,'zones'),s=ledsDe(z),t=z.includes('touche'),pose=(x,b)=>{n.p.zones=zonesDe(x,b);enreg();ancre.textContent=T(nomZones(n.p.zones));rendre()};
    const k=stick('',sv=>{sv.onclick=e=>{const l=e.target.dataset.l;if(l==null)return;const x=new Set(s);x.has(+l)?x.delete(+l):x.add(+l);pose(x,t)}});for(let l=0;l<20;l++)k.mettre(l,s.has(l)?'#ffffff':null);
    P.replaceChildren(el('em',{textContent:'Clique sur les LED ou sur un groupe'+(cote=='deux'?' (les deux sticks)':'')}),el('div',{className:'carte'},k.s,...choixLeds(s,t,pose)),el('em',{textContent:'Double-clic : seulement celui-là'}))};
  rendre();document.body.append(P);bpPoser(P,ancre.getBoundingClientRect())}
function bpPoser(P,a){const b=P.getBoundingClientRect();P.style.left=Math.max(8,Math.min(a.left,innerWidth-b.width-8))+'px';P.style.top=Math.max(8,Math.min(a.bottom+6,innerHeight-b.height-8))+'px'}

/* ---------- Fils ---------- */
const bpPoint=(x,y)=>{const r=$('toile').getBoundingClientRect(),v=vueDe();return[(x-r.left-$('toile').clientLeft-v.x)/v.z,(y-r.top-$('toile').clientTop-v.y)/v.z]};
const pinEl=(n,p,s)=>$('noeuds').querySelector(`.pin[data-n="${n}"][data-p="${p}"][data-s="${s}"]`);
const pinPos=e=>{const r=e.getBoundingClientRect();return bpPoint(r.left+r.width/2,r.top+r.height/2)};
const courbe=([a,b],[c,d])=>{const k=Math.max(36,Math.min(150,Math.abs(c-a)*.5+(c<a?50:0)));return`M${a} ${b}C${a+k} ${b} ${c-k} ${d} ${c} ${d}`};
const typeDe=l=>genreDe(nd(l.de[0]).t).sorties.find(s=>s[0]==l.de[1])[2];
function bpFils(){$('fils').replaceChildren(...bp.liens.map(l=>{const a=pinEl(...l.de,1),b=pinEl(...l.a,0),g=svg('g',{class:classe(typeDe(l))+(l==bpFil?' sel':'')}),d=courbe(pinPos(a),pinPos(b));g.append(svg('path',{class:'fil',d}),svg('path',{class:'prise',d}));g.l=l;return g}))}
function bpFlux(){const o=F.bp;if(!bp||!o||o.id!=bp.id)return;
  for(const k in bpEls){const e=bpEls[k],v=o.v[k];if(e.t=='n'){const t=v==null?'':Math.abs(v)>=100?Math.round(v)+'':(+v).toFixed(2).replace('.',VIRG);if(e.va.textContent!=t)e.va.textContent=t}else if(e.t=='c')e.va.style.background=v||'none';else if(e.t=='b')e.i.classList.toggle('oui',v>.5||e.i.classList.contains('lie'))}
  // Les curseurs montrent la vraie valeur, qu'elle vienne d'un fil ou d'une action.
  for(const g of $('noeuds').querySelectorAll('.glis')){const x=o.vars[g.nom];if(x==null||g.tenu||document.activeElement==g&&Date.now()-actif<600)continue;if(x<+g.min)g.min=x;if(x>+g.max)g.max=x;if(Math.abs(g.value-x)>1e-4)g.value=x}
  const tops=new Set(o.tops);for(const g of $('fils').children){if(!g.l)continue;const k=g.l.de.join('.');g.classList.toggle('top',tops.has(k));g.classList.toggle('on',g.classList.contains('b')&&o.v[k]>.5)}
  if($('bpaide').dataset.trop!=o.trop+''){$('bpaide').dataset.trop=o.trop;bpAide()}bpVars()}
function bpAide(t){if(!t&&bpAide.m)return;const A=$('bpaide'),trop=F.bp?.trop&&F.bp.id==bp?.id;A.className=t||trop?'err':'';
  A.textContent=T(t||(trop?'Des actions tournent en rond sans attendre : ajoute un bloc « Attendre » dans la boucle.':bp?'Clic droit : ajouter un bloc. Clic droit maintenu : se déplacer. Molette : zoom. Alt+clic : couper un fil. Suppr : effacer.':''));
  clearTimeout(bpAide.m);bpAide.m=t?setTimeout(()=>{bpAide.m=0;bpAide()},3500):0}
/* Une donnée peut-elle revenir à son point de départ ? */
function enRond(de,a){const vu=new Set(),f=i=>{if(i==de)return true;if(vu.has(i)||MEMOIRE.includes(nd(i).t))return false;vu.add(i);return bp.liens.some(l=>l.de[0]==i&&typeDe(l)!='x'&&f(l.a[0]))};return!MEMOIRE.includes(nd(de).t)&&f(a)}
function relier(s,e){const ts=genreDe(nd(s[0]).t).sorties.find(x=>x[0]==s[1])[2],te=genreDe(nd(e[0]).t).entrees.find(x=>x[0]==e[1])[2];
  if(!compat(ts,te))return bpAide('Ces deux prises ne vont pas ensemble : relie des prises de même couleur.'),false;
  if(ts!='x'&&enRond(s[0],e[0]))return bpAide('Impossible : cette valeur dépendrait d’elle-même.'),false;
  bp.liens=bp.liens.filter(l=>!(l.a+''==e+''&&(ts!='x'||l.de+''==s+'')));bp.liens.push({de:s,a:e});return true}

/* ---------- Édition ---------- */
const nouvelId=()=>Math.max(0,...bp.noeuds.map(n=>n.id))+1;
function bpAjoute(t,[x,y]){if(bp.noeuds.length>=300)return;const n={id:nouvelId(),t,x:Math.round(x/10)*10,y:Math.round(y/10)*10,p:{}};bp.noeuds.push(n);bpSel=new Set([n.id]);bpFil=null;return n}
function bpEffacer(){if(bpFil){bp.liens=bp.liens.filter(l=>l!=bpFil);bpFil=null}else{if(!bpSel.size)return;bp.noeuds=bp.noeuds.filter(n=>!bpSel.has(n.id));bp.liens=bp.liens.filter(l=>!bpSel.has(l.de[0])&&!bpSel.has(l.a[0]));bpSel.forEach(i=>delete bpForces[i]);bpSel.clear()}bpChange();bpInfo()}
function bpCopier(){if(bpSel.size)bpPresse=clone({noeuds:bp.noeuds.filter(n=>bpSel.has(n.id)),liens:bp.liens.filter(l=>bpSel.has(l.de[0])&&bpSel.has(l.a[0]))})}
function bpColler(){if(!bpPresse||bp.noeuds.length+bpPresse.noeuds.length>300)return;const d=nouvelId(),c=clone(bpPresse),m={};c.noeuds.forEach((n,i)=>{m[n.id]=d+i;n.id=d+i;n.x+=30;n.y+=30});c.liens.forEach(l=>{l.de[0]=m[l.de[0]];l.a[0]=m[l.a[0]]});
  bp.noeuds.push(...c.noeuds);bp.liens.push(...c.liens);bpSel=new Set(c.noeuds.map(n=>n.id));bpPresse.noeuds.forEach(n=>{n.x+=30;n.y+=30});bpChange();bpInfo()}
function bpCadrer(){if(!bp)return;const T=$('toile'),v=vueDe(),r=[...$('noeuds').children].map(e=>[e.offsetLeft,e.offsetTop,e.offsetLeft+e.offsetWidth,e.offsetTop+e.offsetHeight]);if(!r.length)return;
  const a=Math.min(...r.map(x=>x[0])),b=Math.min(...r.map(x=>x[1])),c=Math.max(...r.map(x=>x[2])),d=Math.max(...r.map(x=>x[3])),W=T.clientWidth-50,H=T.clientHeight-100;
  v.z=Math.max(.1,Math.min(1.4,W/(c-a),H/(d-b)));v.x=25+(W-(c-a)*v.z)/2-a*v.z;v.y=58+(H-(d-b)*v.z)/2-b*v.z;bpPlace()}
/* Menu des blocs ; depuis un fil lâché dans le vide, seulement ceux qui s'y branchent. */
function bpMenu(x,y,ou,fil){document.querySelector('.pop')?.remove();const q=el('input',{type:'text',placeholder:'Chercher un bloc',ariaLabel:'Chercher un bloc'}),L=el('div',{className:'gr3'}),P=el('div',{className:'pop menu',role:'dialog'},q,L);let k=0,l=[];
  const simple=t=>t.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
  const prise=g=>fil&&(fil.s?g.entrees:g.sorties).filter(p=>compat(fil.t,p[2])).sort((a,b)=>(b[2]==fil.t)-(a[2]==fil.t))[0];
  const prend=g=>{P.remove();const n=bpAjoute(g.id,ou),p=prise(g);if(fil&&p)fil.s?relier([fil.n,fil.p],[n.id,p[0]]):relier([n.id,p[0]],[fil.n,fil.p]);bpChange();bpInfo();$('toile').focus()};
  const rendre=()=>{const m=simple(q.value);l=C.genres.filter(g=>(!fil||prise(g))&&simple(T(g.nom)+' '+T(g.famille)+' '+T(g.aide)).includes(m)).sort((a,b)=>m?simple(T(b.nom)).includes(m)-simple(T(a.nom)).includes(m):0);k=Math.min(k,Math.max(0,l.length-1));
    const o=[];L.replaceChildren(...Object.keys(FAM).map(f=>{const s=l.filter(g=>g.famille==f);return s.length&&el('section',{style:'--fa:'+FAM[f]},el('h4',{textContent:f}),...s.map(g=>{o.push(g);return el('button',{textContent:g.nom,title:g.aide,className:g==l[k]&&m?'on':'',onclick(){prend(g)}})}))}).filter(Boolean));if(!l.length)L.append(el('p',{textContent:'Aucun bloc ne correspond.'}))};
  q.oninput=()=>{k=0;rendre()};q.onkeydown=e=>{if(e.key=='Enter'&&l[k])prend(l[k]);if(e.key=='ArrowDown'||e.key=='ArrowUp'){e.preventDefault();k=(k+(e.key=='ArrowDown'?1:-1)+l.length)%l.length;rendre()}};
  rendre();document.body.append(P);bpPoser(P,{left:x,bottom:y-6});q.focus()}

/* ---------- Souris et clavier ---------- */
function bpInit(){const T=$('toile');let espace=false;
  $('bpneuf').append(opt('','Nouveau blueprint…'),opt('vide','Vide'),el('optgroup',{label:'À partir d’un exemple'},...C.modeles.map((m,i)=>opt(i,m.nom))));
  $('bpneuf').onchange=e=>{const v=e.target.value;e.target.value='';if(v)bpCreer(v=='vide'?bpVide():C.modeles[v])};
  $('bpfic').append(el('button',{textContent:'Partager',title:'Enregistre ce blueprint dans un fichier .led',onclick(){if(!bp)return;const u=new Set(bp.noeuds.map(n=>n.p.anim)),a=el('a',{href:URL.createObjectURL(new Blob([JSON.stringify({starled_blueprint:1,blueprint:bp,animations:cfg.animations.filter(x=>u.has('perso:'+x.id))},null,1)],{type:'application/octet-stream'})),download:bp.nom.replace(/[^\p{L}\d]+/gu,'-').toLowerCase()+'.led'});a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000)}}),
    el('button',{textContent:'Importer',onclick(){$('bpimp').click()}}),el('button',{textContent:'Dupliquer',onclick(){if(bp)bpCreer(bp)}}),el('button',{textContent:'Supprimer',title:'Annuler le rend',onclick(){if(!bp)return;cfg.blueprints=cfg.blueprints.filter(b=>b!=bp);enreg();bpChoisir(cfg.blueprints[0]||null)}}));
  const importer=async f=>{if(!f)return;const av=JSON.stringify(cfg);
    try{const d=JSON.parse(await f.text());if(!d.starled_blueprint||!Array.isArray(d.blueprint.noeuds)||d.blueprint.noeuds.some(n=>!genreDe(n.t)))throw 0;
      for(const a of d.animations||[]){const v=a.id;a.id=neufId();a.nom=nomLibre(a.nom);cfg.animations.push(a);d.blueprint.noeuds.forEach(n=>{if(n.p?.anim=='perso:'+v)n.p.anim='perso:'+a.id})}
      d.blueprint.noeuds.forEach(n=>n.p||={});const b={...bpVide(),...d.blueprint,id:neufId(),actif:true,nom:bpLibre(String(d.blueprint.nom||'Blueprint'))};cfg.blueprints.push(b);await garder();if(sauve!=JSON.stringify(cfg))throw 0;bpChoisir(b)}
    catch{cfg=JSON.parse(av);bpRetrouver();bpOuvrir();msg='Ce fichier n’est pas un blueprint valable';etat()}};
  $('bpimp').onchange=e=>{const f=e.target.files[0];e.target.value='';importer(f)};
  // Un fichier .led lâché sur le plan. Ailleurs dans la fenêtre : rien, plutôt que de quitter la page.
  addEventListener('dragover',e=>e.preventDefault());addEventListener('drop',e=>{e.preventDefault();if(vue=='Blueprints')importer(e.dataTransfer.files[0])});
  // Largeur du volet des joysticks, au choix.
  const D=$('bpdroite'),large=v=>{const m=innerWidth*.6;v=Math.round(Math.max(330,Math.min(m,v)));$('Blueprints').style.setProperty('--dr',v+'px');return v};
  if(+localStorage.bpLarge)large(+localStorage.bpLarge);
  $('bptire').onpointerdown=e=>{const x=e.clientX,w=D.offsetWidth;let v=w;e.target.setPointerCapture(e.pointerId);e.target.onpointermove=m=>{v=large(w+x-m.clientX)};e.target.onpointerup=e.target.onpointercancel=()=>{e.target.onpointermove=null;if(v!=w){localStorage.bpLarge=v;bpCadrer()}}};
  $('bptire').ondblclick=()=>{delete localStorage.bpLarge;$('Blueprints').style.removeProperty('--dr');bpCadrer()};
  T.oncontextmenu=e=>e.preventDefault();
  T.onwheel=e=>{if(!bp||e.target.closest('#bptiroir'))return;e.preventDefault();const v=vueDe(),r=T.getBoundingClientRect(),x=e.clientX-r.left,y=e.clientY-r.top,z=Math.max(.1,Math.min(2.5,v.z*Math.exp(-Math.sign(e.deltaY)*.12)));v.x=x-(x-v.x)*z/v.z;v.y=y-(y-v.y)*z/v.z;v.z=z;bpPlace()};
  T.onpointerdown=e=>{if(!bp||e.target.closest('#bpbarre,.depart,#bptiroir'))return;const pi=e.target.closest('.pin'),bl=e.target.closest('.nd');
    if(e.button==1||e.button==2||espace)return voler(e);if(e.button)return;
    if(pi)return tirer(e,pi);if(e.target.closest('input,select,button,textarea'))return;
    const f=e.target.closest('#fils g');T.focus({preventScroll:true});
    if(f){if(e.altKey){bp.liens=bp.liens.filter(l=>l!=f.l);return bpChange()}bpFil=f.l;bpSel.clear();marque2();bpInfo();return}
    bpFil=null;if(bl)return porter(e,+bl.dataset.id);encadrer(e)};
  const suivre=(e,bouge,fin)=>{T.setPointerCapture(e.pointerId);const m=x=>bouge(x),f=x=>{T.removeEventListener('pointermove',m);T.removeEventListener('pointerup',f);T.removeEventListener('pointercancel',f);fin(x)};T.addEventListener('pointermove',m);T.addEventListener('pointerup',f);T.addEventListener('pointercancel',f)};
  const marque2=()=>{for(const d of $('noeuds').children)d.classList.toggle('sel',bpSel.has(+d.dataset.id));for(const g of $('fils').children)g.classList.toggle('sel',g.l==bpFil)};
  function voler(e){e.preventDefault();const v=vueDe(),x=v.x-e.clientX,y=v.y-e.clientY;let loin=false;
    suivre(e,m=>{if(!loin&&Math.hypot(m.clientX-e.clientX,m.clientY-e.clientY)<5)return;loin=true;T.classList.add('vole');v.x=x+m.clientX;v.y=y+m.clientY;bpPlace()},()=>{T.classList.remove('vole');if(!loin&&e.button==2)bpMenu(e.clientX,e.clientY,bpPoint(e.clientX,e.clientY))})}
  function porter(e,i){if(e.shiftKey){bpSel.has(i)?bpSel.delete(i):bpSel.add(i)}else if(!bpSel.has(i))bpSel=new Set([i]);marque2();bpInfo();const z=vueDe().z,l=bp.noeuds.filter(n=>bpSel.has(n.id)).map(n=>[n,n.x,n.y,$('noeuds').querySelector(`[data-id="${n.id}"]`)]);let loin=false;
    suivre(e,m=>{const x=Math.round((m.clientX-e.clientX)/z/10)*10,y=Math.round((m.clientY-e.clientY)/z/10)*10;if(!loin&&!x&&!y)return;loin=true;for(const[n,a,b,d]of l){n.x=a+x;n.y=b+y;d.style.left=n.x+'px';d.style.top=n.y+'px'}bpFils()},()=>{if(loin)enreg()})}
  function encadrer(e){const K=$('cadre'),r=T.getBoundingClientRect(),av=e.shiftKey?new Set(bpSel):new Set();bpSel=new Set(av);marque2();
    suivre(e,m=>{const a=Math.min(e.clientX,m.clientX),b=Math.min(e.clientY,m.clientY),c=Math.max(e.clientX,m.clientX),d=Math.max(e.clientY,m.clientY);K.hidden=false;Object.assign(K.style,{left:a-r.left+'px',top:b-r.top+'px',width:c-a+'px',height:d-b+'px'});
      bpSel=new Set(av);for(const n of $('noeuds').children){const q=n.getBoundingClientRect();if(q.right>a&&q.left<c&&q.bottom>b&&q.top<d)bpSel.add(+n.dataset.id)}marque2()},()=>{K.hidden=true;bpInfo()})}
  function tirer(e,pi){e.preventDefault();let n=+pi.dataset.n,p=pi.dataset.p,s=pi.dataset.s=='1',t=pi.dataset.t,change=false;
    if(e.altKey){bp.liens=bp.liens.filter(l=>s?l.de+''!=[n,p]+'':l.a+''!=[n,p]+'');return bpChange()}
    // Reprendre le fil déjà branché sur une entrée : on le tire depuis sa source.
    const v=!s&&t!='x'&&bp.liens.find(l=>l.a+''==[n,p]+'');if(v){bp.liens=bp.liens.filter(l=>l!=v);change=true;[n,p]=v.de;s=true;t=typeDe(v);bpDessine()}
    const dep=pinPos(pinEl(n,p,s?1:0)),g=svg('g',{class:classe(t)+' on'}),f=svg('path',{class:'fil'});g.append(f);$('fils').append(g);T.classList.add('tire');
    for(const x of $('noeuds').querySelectorAll('.pin'))x.classList.toggle('non',(x.dataset.s=='1')==s||!compat(t,x.dataset.t)||+x.dataset.n==n&&t!='x');
    suivre(e,m=>{const q=bpPoint(m.clientX,m.clientY);f.setAttribute('d',s?courbe(dep,q):courbe(q,dep))},m=>{T.classList.remove('tire');g.remove();
      const u=document.elementFromPoint(m.clientX,m.clientY),bloc=u?.closest('.nd');let c=u?.closest('.pin');
      // Lâché sur le bloc plutôt que pile sur la prise : on prend la première qui convient.
      if(!c&&bloc&&+bloc.dataset.id!=n)c=[...bloc.querySelectorAll('.pin')].filter(x=>(x.dataset.s=='1')!=s&&compat(t,x.dataset.t)).sort((a,b)=>(b.dataset.t==t)-(a.dataset.t==t)||a.classList.contains('lie')-b.classList.contains('lie'))[0];
      const loin=Math.hypot(m.clientX-e.clientX,m.clientY-e.clientY)>8;
      if(c&&(c.dataset.s=='1')!=s){const o=[+c.dataset.n,c.dataset.p];if(!relier(...(s?[[n,p],o]:[o,[n,p]]))&&v)bp.liens.push(v);bpChange()}
      else{if(change)enreg();bpDessine();if(loin&&!bloc&&u&&T.contains(u))bpMenu(m.clientX,m.clientY,bpPoint(m.clientX+(s?0:-180),m.clientY-20),{n,p,s,t})}})}
  addEventListener('keydown',e=>{if(vue!='Blueprints'||!bp||/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName))return;
    if(e.key==' '&&e.target==T){espace=true;e.preventDefault()}
    if(e.key=='Delete'||e.key=='Backspace')bpEffacer();
    if(e.key=='f'&&!e.ctrlKey)bpCadrer();
    if(e.ctrlKey&&'acvd'.includes(e.key)){if(e.key=='c'&&getSelection()+'')return;e.preventDefault();if(e.key=='a'){bpSel=new Set(bp.noeuds.map(n=>n.id));marque2();bpInfo()}if(e.key=='c')bpCopier();if(e.key=='v')bpColler();if(e.key=='d'){bpCopier();bpColler()}}});
  addEventListener('keyup',e=>{if(e.key==' ')espace=false})}
