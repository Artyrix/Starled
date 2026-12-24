/* Page Presets : des ambiances toutes prêtes, choisies ici, au sélecteur à crans ou à la molette. */
let pr=null,prPage='Combat',vuP=null;
const CRAN=n=>n>=20&&n<=23;
const prCles=()=>[...cfg.regles.map(r=>['regle:'+r.nom,r]),...cfg.blueprints.map(b=>['bp:'+b.id,b])];
const prPhoto=()=>Object.fromEntries(prCles().map(([k,x])=>[k,x.actif]));
/* Même règle que Config::utiliser dans le moteur : ce que le preset ne connaît pas ne change pas. */
function prMettre(id){const p=cfg.presets.find(p=>p.id==id);if(!p)return false;for(const[k,x]of prCles())x.actif=p.effets[k]??x.actif;cfg.luminosite=p.luminosite;cfg.preset=id;return true}
/* Le moteur a changé de preset depuis un joystick : la page fait pareil, sans l'inscrire dans « Annuler ». */
function prFlux(){if(!F.preset)return;const[n,id]=F.preset,neuf=vuP==null?id!=cfg.preset:n!=vuP;vuP=n;if(!neuf||!prMettre(id))return;
  gesteVu=geste;enreg();const ecrit=document.activeElement?.matches('input[type=text],input[type=number],textarea');
  if(vue=='Effets'){liste();if(!ecrit&&!document.querySelector('.pop'))edit()}else if(vue=='Blueprints')bpListe();else if(vue=='Presets'&&!ecrit)presets();else if(vue=='Réglages'&&!ecrit)general()}
/* Boutons d'un preset ou de la molette. Un bouton ne sert qu'à une chose. */
function prBoutons(l,apres){return[...l.map((b,i)=>el('button',{className:'z',title:'Retirer',textContent:nomBouton(...b)+' ×',onclick(){l.splice(i,1);enreg();presets()}})),
  el('button',{className:'z',textContent:'Apprendre',onclick(e){const x=e.currentTarget;x.textContent=T('Appuie ou tourne…');x.classList.add('on');apprBp=b=>{
    for(const m of[...cfg.presets.map(p=>p.boutons),cfg.preset_suivant,cfg.preset_precedent])for(let i=m.length;i--;)if(m[i]+''==b+'')m.splice(i,1);
    l.push(b);apres?.(b);enreg();presets()}}})]}
function presets(){const G=$('p1'),K=$('p2'),L=cfg.presets,utilise=p=>{prMettre(p.id);enreg();presets()};apprBp=null;if(!L.includes(pr))pr=L.find(p=>p.id==cfg.preset)||L[0]||null;
  const creer=(p,nom)=>{if(L.length>=24)return;const base=T(nom);let n=base,i=2;while(L.some(x=>x.nom==n))n=base+' '+i++;pr={...p,id:neufId(),nom:n,boutons:[]};L.push(pr);enreg();presets()};
  G.replaceChildren(el('h2',{textContent:'Presets'}),el('p',{textContent:'Un preset retient quels effets et quels blueprints sont allumés, et la luminosité.'}),
    el('div',{id:'prs'},...L.map(p=>el('div',{className:'r'+(p==pr?' sel':'')+(p.id==cfg.preset?' joue':''),tabIndex:0,onclick(){pr=p;presets()},onkeydown(e){if(e.key=='Enter'&&e.target==e.currentTarget){pr=p;presets()}}},
      el('span',{textContent:p.nom,title:p.nom}),el('small',{textContent:p.boutons.map(b=>nomBouton(...b)).join(', ')}),el('button',{textContent:p.id==cfg.preset?'Choisi':'Utiliser',onclick(e){e.stopPropagation();pr=p;utilise(p)}})))),
    el('div',{className:'l bas'},el('button',{className:L.length?'':'on',textContent:'Nouveau preset',title:'Part de ce qui est allumé maintenant',disabled:L.length>=24,onclick(){creer({luminosite:cfg.luminosite,effets:prPhoto()},'Mon preset')}})),
    ...(L.length>1?[el('h2',{textContent:'Molette',style:'margin-top:auto'}),el('p',{textContent:'Une molette fait un appui à chaque cran : elle passe au preset suivant ou précédent.'}),
      ...[['Suivant',cfg.preset_suivant],['Précédent',cfg.preset_precedent]].map(([t,l])=>el('div',{className:'t',style:'grid-template-columns:90px minmax(0,1fr)'},el('span',{textContent:t}),el('div',{className:'l'},...prBoutons(l))))]:[]));
  if(!pr){K.replaceChildren(el('h2',{textContent:'Une ambiance par cran'}),el('ol',{className:'gpas'},...['Dans « Effets », coche ce que tu veux voir en combat, par exemple.','Reviens ici et clique sur « Nouveau preset ».','Clique sur « Apprendre », puis tourne le sélecteur de la base sur le cran voulu.','Recommence pour chaque ambiance : tourner le sélecteur suffit ensuite à en changer.'].map(t=>el('li',{},el('span',{textContent:t})))));return}
  const p=pr,encours=p.id==cfg.preset,pages=[...C.pages,'Blueprints'],de=n=>n=='Blueprints'?cfg.blueprints.map(b=>['bp:'+b.id,b]):cfg.regles.filter(r=>r.page==n).map(r=>['regle:'+r.nom,r]);if(!pages.includes(prPage))prPage='Combat';
  const mis=([k,x])=>p.effets[k]??x.actif,pose=(l,v)=>{for(const[k]of l)p.effets[k]=v;if(encours)prMettre(p.id);enreg();presets()},ici=de(prPage),i=L.indexOf(p),bouge=d=>{L.splice(i,1);L.splice(i+d,0,p);enreg();presets()};
  K.replaceChildren(el('div',{className:'form'},
      el('em',{textContent:'Nom'}),el('input',{type:'text',value:p.nom,maxLength:30,ariaLabel:'Nom',oninput(e){p.nom=e.target.value;enreg()},onchange(){presets()}}),
      el('em',{textContent:'Cran ou bouton'}),el('div',{className:'l'},...prBoutons(p.boutons,b=>{if(CRAN(b[1]))prMettre(p.id)})),
      el('em',{textContent:'Luminosité'}),curseur(p.luminosite,0,1,.01,v=>Math.round(v*100)+' %',v=>{p.luminosite=v;if(encours)cfg.luminosite=v})),
    el('div',{className:'l cat',style:'margin-top:16px'},...pages.map(n=>{const l=de(n);return el('button',{textContent:T(n)+' '+l.filter(mis).length+'/'+l.length,className:n==prPage?'on':'',onclick(){prPage=n;presets()}})})),
    el('div',{id:'pre'},...ici.map(x=>el('label',{className:'l'},el('input',{type:'checkbox',checked:mis(x),onchange(e){pose([x],e.target.checked)}}),el('span',{textContent:x[1].nom,title:x[1].nom})))),
    el('div',{className:'l'},el('button',{className:'z',textContent:'Tout cocher',onclick(){pose(ici,true)}}),el('button',{className:'z',textContent:'Tout décocher',onclick(){pose(ici,false)}})),
    el('div',{className:'l',style:'margin-top:auto'},el('button',{className:encours?'':'on',disabled:encours,textContent:encours?'Choisi':'Utiliser',onclick(){utilise(p)}}),
      el('button',{textContent:'Reprendre ce qui est allumé',title:'Remplace ce preset par les effets et la luminosité du moment',onclick(){p.effets=prPhoto();p.luminosite=cfg.luminosite;enreg();presets()}}),
      el('button',{textContent:'Dupliquer',disabled:L.length>=24,onclick(){creer(clone(p),p.nom)}}),
      el('button',{textContent:'Plus haut',disabled:!i,onclick(){bouge(-1)}}),el('button',{textContent:'Plus bas',disabled:i==L.length-1,onclick(){bouge(1)}}),
      el('button',{textContent:'Supprimer',title:'Annuler le rend',onclick(){L.splice(i,1);if(encours)cfg.preset='';pr=L[Math.min(i,L.length-1)]||null;enreg();presets()}})))}
