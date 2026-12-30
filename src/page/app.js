const $=i=>document.getElementById(i),H={'X-Starled':'1','Content-Type':'application/json'};
/* Tout ce qui s'affiche passe par T (langue.js) ; ce que le joueur tape (value) n'y passe pas. */
let T=s=>s,langue='fr',VIRG=',';
const AFFICHE=new Set(['textContent','title','ariaLabel','placeholder','label']);
const el=(t,p={},...k)=>{const e=document.createElement(t);for(let[a,v]of Object.entries(p)){if(AFFICHE.has(a))v=T(v);a in e?e[a]=v:e.setAttribute(a,v)}e.append(...k.map(T));return e};
const NT={tir:'Tir',autodestruction:'Autodestruction',perso1:'Perso 1',perso2:'Perso 2',perso3:'Perso 3',perso4:'Perso 4'};
const VUES=['Effets','Blueprints','Presets','Animations','Constructeurs','Test','Joysticks','Réglages','Guide'],AN=[4,5,6,11,12,13,14,15],TOUT=['pouce','logo','anneau','boutons_gauche','boutons_droite'];
const PAL=['#ffffff','#ffd080','#ffa020','#ff4000','#ff0000','#ff0060','#ff20ff','#8020ff','#2040ff','#0090ff','#20ffff','#00ff90','#40ff20','#c0ff00','#38342c','#000000'];
let C,cfg,ori,vue='Effets',page='Combat',sel=null,dec=0,appr=null,vuB=0,F={},minut,msg='',sauve='',passe=[],actif=Date.now(),hist=[];
let mq=null,an=null,et=0,outil='@accent1',jumeau=true,joue=false,finJeu=0,copie=null;
const lib=i=>T((C.signaux.find(s=>s[0]==i)||[])[2]||i), gen=i=>(C.signaux.find(s=>s[0]==i)||[])[1];
const clone=x=>structuredClone(x),persoDe=r=>r.anim.startsWith('perso:')?cfg.animations.find(a=>'perso:'+a.id==r.anim):null;
const plein=l=>Object.fromEntries(l.map(x=>[x[0],x]));
const total=a=>a.etapes.reduce((s,e)=>s+e.ms,0),neufId=()=>Math.random().toString(36).slice(2,10);
const N='http://www.w3.org/2000/svg',svg=(t,a)=>{const e=document.createElementNS(N,t);for(const k in a)e.setAttribute(k,a[k]);return e};
/* SOL-R dessiné d'après photos : base vue de dessus, tête de la poignée au-dessus. */
const Z=(()=>{const p=(a,r)=>[200+r*Math.sin(a),400-r*Math.cos(a)].map(v=>v.toFixed(1)).join(' ');
  const o={0:'M182.5 95.6A33 33 0 1 1 217.5 95.6C211 99.5 208.500 103 208.500 109V127a8.500 8.500 0 0 1-17 0V109C191.500 103 189 99.500 182.500 95.600Z',
    1:'M179 291L200 252L205.500 261L197 279L205 274L199.500 291Z',3:'M203.500 288L211.500 268.500L223 288Z',2:'M174 295H226L230 303H170Z'};
  AN.forEach((l,i)=>{const a=(i-.5)*Math.PI/4,b=(i+.5)*Math.PI/4;o[l]='M'+p(a,73)+'A73 73 0 0 1 '+p(b,73)});
  const b={17:[47,376,5],16:[91,376,6],18:[47,418,7],19:[91,418,8],7:[309,376,17],8:[353,376,16],10:[309,418,19],9:[353,418,18]};return{o,b}})();
function ledSvg(l,net){const b=Z.b[l];
  if(b)return`<rect x="${b[0]-17}" y="${b[1]-17}" width="34" height="34" rx="5" fill="currentColor" fill-opacity="${net?.07:.16}" stroke="currentColor" stroke-width="3.4"/>`+(net?`<text x="${b[0]+12}" y="${b[1]+12}" text-anchor="end" fill="currentColor">${b[2]}</text>`:'');
  return l>=1&&l<=3?`<path d="${Z.o[l]}" fill="currentColor"/>`:`<path d="${Z.o[l]}" fill="none" stroke="currentColor" stroke-width="${l?5.6:4.6}"/>`}
const DECOR=(()=>{const sw=(x,a,b)=>`<g transform="translate(${x} 331)"><rect x="-18" y="-9" width="36" height="19" rx="3" fill="#050606" stroke="#2c3033"/><rect x="-15" y="0" width="30" height="9" rx="1.500" fill="#26292b"/><path d="M-13 2v5M-9 2v5M-5 2v5M-1 2v5M3 2v5M7 2v5M11 2v5" stroke="#0c0d0e" stroke-width="1.500"/><text y="-14" text-anchor="middle">${a}</text><text y="22" text-anchor="middle">${b}</text></g>`;
  const tex=(d)=>`<path d="${d}" fill="url(#maille)" stroke="#2b2f32"/>`,m=s=>s+`<g transform="matrix(-1 0 0 1 400 0)">${s}</g>`;
  const dents=[...Array(24)].map((_,i)=>{const a=i*15*Math.PI/180;return`M${(76+26*Math.cos(a)).toFixed(1)} ${(463+26*Math.sin(a)).toFixed(1)}L${(76+30*Math.cos(a)).toFixed(1)} ${(463+30*Math.sin(a)).toFixed(1)}`}).join('');
  return`<g fill="#17191a">${m('<path d="M70 214L78 190H112L120 214ZM14 268L-2 276V300L14 304ZM18 482L2 488V512L22 516Z"/>')}</g>
<path d="M55 206H345L394 258V506L343 562H57L6 506V258Z" fill="url(#coque)" stroke="#8d8b85" stroke-width=".8"/>
<path d="M58 213H342L387 261V503L340 555H60L13 503V261Z" fill="url(#plaque)" stroke="#000"/>
<path d="M112 222H288V312L268 334H258A88 88 0 0 0 142 334H132L112 312Z" fill="#0a0b0c" stroke="#26292c"/>
<path d="M112 540V404A88 88 0 0 1 288 404V540L280 549H120Z" fill="#0f1011" stroke="#26292c"/>
${tex('M62 219H84L19 288V264Z')+`<g transform="matrix(-1 0 0 1 400 0)">${tex('M62 219H84L19 288V264Z')}</g>`+tex('M19 478L84 549H62L19 501Z')}
<path d="M302 540L368 472V482L311 541ZM372 468L380 460V470L372 478ZM297 545L300 542V549H293Z" fill="#6d7478"/>
<g class="gr">${sw(47,1,2)+sw(91,3,4)+sw(309,14,15)+sw(353,12,13)}
<text x="69" y="308" text-anchor="middle">SWITCH</text><text x="331" y="308" text-anchor="middle">SWITCH</text>
<g transform="translate(0 8)"><path d="${dents}" stroke="#b9bdc0" stroke-width=".9"/><text x="40" y="446">9</text><text x="33" y="488">10</text><path d="M114 460h7l-3.500 6Z" fill="none" stroke="#b9bdc0" stroke-width=".8"/><text x="123" y="467">11</text>
<text x="294" y="494">20</text><text x="309" y="503">21</text><text x="328" y="503">22</text><text x="344" y="494">23</text></g></g>
<g transform="translate(0 8)"><circle cx="76" cy="464" r="23" fill="#08090a" stroke="#303437"/><circle cx="76" cy="460" r="19" fill="#1c1e20" stroke="#34383b" stroke-dasharray="3 2.500"/>
<circle cx="325" cy="464" r="20" fill="#08090a" stroke="#303437"/><path d="M314 453L336 475M318 449L340 471" stroke="#2c3033" stroke-width="9" stroke-linecap="round"/><path d="M322 470L314 480" stroke="#f2f2f0" stroke-width="3" stroke-linecap="round"/></g>
<circle cx="200" cy="400" r="86" fill="#0c0d0e" stroke="#202326"/><circle cx="200" cy="400" r="62" fill="#111213" stroke="#25282a"/>
<g fill="#050606" stroke="#33373a">${[[-45,-45],[45,-45],[-45,45],[45,45]].map(([x,y])=>`<circle cx="${200+x}" cy="${400+y}" r="4.200"/>`).join('')}</g>
<circle cx="200" cy="400" r="40" fill="#070808" stroke="#1f2224"/><circle cx="200" cy="400" r="33" fill="none" stroke="#b7bfc4" stroke-width="6" stroke-dasharray="4.100 1.900" opacity=".5"/><circle cx="200" cy="400" r="26" fill="#17191a" stroke="#2f3336"/>
<rect x="141" y="484" width="118" height="58" rx="3" fill="#0a0c10" stroke="#24282c"/><rect x="195" y="488" width="10" height="50" fill="#000"/>
<g fill="#8b9195">${[0,1,2,3].map(i=>`<rect x="154" y="${491+i*9.500}" width="12" height="2.600" rx="1"/><rect x="234" y="${491+i*9.500}" width="12" height="2.600" rx="1"/>`).join('')}</g>
<g class="gr"><text x="160" y="538" text-anchor="middle">01</text><text x="240" y="538" text-anchor="middle">02</text></g>
<rect x="171" y="499" width="58" height="22" rx="7" fill="#191b1d" stroke="#3a3f42"/><path d="M176 504h48" stroke="#3c4145"/>
<path d="M150 150C160 168 160 184 157 204H243C240 184 240 168 250 150Z" fill="url(#col)"/>
<path d="M200 20C262 20 306 38 306 88C306 120 288 140 262 152C250 158 246 166 245 178H155C154 166 150 158 138 152C112 140 94 120 94 88C94 38 138 20 200 20Z" fill="url(#coque)" stroke="#8d8b85" stroke-width=".8"/>
<path d="M200 27C257 27 299 43 299 88C299 117 283 134 258 146C246 152 238 160 232 170C224 180 176 180 168 170C162 160 154 152 142 146C117 134 101 117 101 88C101 43 143 27 200 27Z" fill="url(#plaque)" stroke="#000"/>
${[[134,78],[266,78]].map(([x,y],i)=>`<circle cx="${x}" cy="${y}" r="25" fill="#060707" stroke="#3a3f42"/><circle cx="${x}" cy="${y-2}" r="21" fill="#1b1d1f"/><path d="${[0,45,90,135].map(a=>{const r=(a+(i?45:22))*Math.PI/180,c=19*Math.cos(r),s=19*Math.sin(r);return i&&a%90?'':`M${(x-c).toFixed(1)} ${(y-2-s).toFixed(1)}L${(x+c).toFixed(1)} ${(y-2+s).toFixed(1)}`}).join('')}" stroke="#08090a" stroke-width="3.500"/><circle cx="${x}" cy="${y-2}" r="6" fill="#141618" stroke="#2f3336"/>`).join('')}
${[156,244].map(x=>`<circle cx="${x}" cy="130" r="15" fill="none" stroke="#c9cccd" stroke-width="1.200"/><circle cx="${x}" cy="130" r="12" fill="#0b0c0d"/><circle cx="${x}" cy="129" r="9" fill="url(#cuivre)"/>`).join('')}
<circle cx="200" cy="68" r="25" fill="#060707"/><circle cx="200" cy="65" r="21" fill="url(#mini)" stroke="#2f3336"/>
<rect x="189" y="141" width="22" height="33" rx="6" fill="#060707" stroke="#303437"/><path d="M193 147h14M193 151h14M193 155h14M193 159h14M193 163h14M193 167h14" stroke="#34383b" stroke-width="2"/>
<g class="gr"><text x="142" y="48" text-anchor="middle">30</text><text x="258" y="48" text-anchor="middle">40</text><text x="139" y="118" text-anchor="end">35</text><text x="261" y="118">39</text></g>`})();
document.body.insertAdjacentHTML('beforeend',`<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs>
<linearGradient id="coque" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#efeee9"/><stop offset="1" stop-color="#c3c1ba"/></linearGradient>
<linearGradient id="plaque" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#232527"/><stop offset="1" stop-color="#131415"/></linearGradient>
<linearGradient id="col" x1="0" y1="0" x2="0" y2="1"><stop offset=".3" stop-color="#dcdad4"/><stop offset="1" stop-color="#dcdad4" stop-opacity="0"/></linearGradient>
<radialGradient id="cuivre" cx=".4" cy=".3"><stop offset="0" stop-color="#e89a62"/><stop offset="1" stop-color="#9c4d22"/></radialGradient>
<radialGradient id="mini" cx=".45" cy=".35"><stop offset="0" stop-color="#34373a"/><stop offset="1" stop-color="#141617"/></radialGradient>
<pattern id="maille" width="6" height="6" patternUnits="userSpaceOnUse"><rect width="6" height="6" fill="#141517"/><path d="M0 6L3 0L6 6Z" fill="#26292c"/></pattern>
<filter id="flou" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="7"/></filter></defs></svg>`);
/* Une LED éteinte garde la teinte grise du plastique translucide. */
const eclaire=c=>{const v=[1,3,5].map(i=>parseInt(c.substr(i,2),16)),k=1-Math.max(...v)/255;return'rgb('+v.map((x,i)=>Math.round(Math.max(x,[52,57,61][i]*k))).join()+')'};
/* rend {fig, s, L (zones à cliquer), mettre(led,couleur|null)} */
function stick(nom,surLed){
  const s=svg('svg',{viewBox:'0 8 400 560'});
  const leds=net=>[...Array(20).keys()].map(l=>`<g data-n="${l}">${ledSvg(l,net)}</g>`).join('');
  const touche=l=>{const b=Z.b[l];return b?`<rect class="led" data-l="${l}" x="${b[0]-21}" y="${b[1]-21}" width="42" height="42" rx="6"/>`:l==0?`<circle class="led" data-l="0" cx="200" cy="68" r="40"/>`:l<4?`<path class="led" data-l="${l}" d="${Z.o[l]}" style="stroke-width:7"/>`:`<path class="led arc" data-l="${l}" d="${Z.o[l]}"/>`};
  s.innerHTML=DECOR+`<g class="lueur" filter="url(#flou)">${leds(0)}</g><g class="net">${leds(1)}</g><g>${[...Array(20).keys()].map(touche).join('')}</g>`;
  const q=c=>[...Array(20).keys()].map(l=>s.querySelector(`.${c} [data-n="${l}"]`)),A=q('lueur'),B=q('net'),L=[...Array(20).keys()].map(l=>s.querySelector(`[data-l="${l}"]`)),vu=[];
  if(surLed)surLed(s);
  return{fig:nom?el('figure',{},s,el('figcaption',{textContent:nom})):s,s,L,mettre(l,c){c=rgb(c);if(vu[l]===c)return;vu[l]=c;
    B[l].style.color=c?eclaire(c):'#50575c';B[l].style.strokeDasharray=c?'':'3 4';A[l].style.color=c||'#000';A[l].style.visibility=!c||c=='#000000'?'hidden':''}}}
/* Couleurs de constructeur : « @role » ou « @role:30 » */
const marque=c=>C.marques.find(m=>m.code==c)||C.marques[0];
const palDe=c=>({...marque(c).couleurs,...(cfg.palettes[c]||{})});
const codeActif=()=>cfg.constructeur!='auto'?cfg.constructeur:F.marque||'RSI';
function rgb(c,code){if(!c||c[0]!='@')return c||null;const[r,p]=c.slice(1).split(':'),h=palDe(code||codeActif())[r]||'#000000',k=(p==null?100:+p)/100;
  return'#'+[1,3,5].map(i=>Math.floor(parseInt(h.substr(i,2),16)*k).toString(16).padStart(2,'0')).join('')}
const nomRole=c=>{const[r,p]=c.slice(1).split(':');return T((C.roles.find(x=>x[0]==r)||[,r])[1]+(p?' à '+p+' %':''))};
/* Choix d'une couleur : du constructeur (avec intensité) ou fixe */
function choisir(ancre,val,cb){
  document.querySelector('.pop')?.remove();
  const P=el('div',{className:'pop',role:'dialog'}),pose=v=>{val=v;cb(v);rendre()};
  function rendre(){const role=val[0]=='@',[r,p]=role?val.slice(1).split(':'):[];
    P.replaceChildren(el('em',{textContent:'Du constructeur ('+marque(codeActif()).nom+')'}),
     el('div',{className:'pal roles'},...C.roles.map(([k,n])=>el('button',{style:'background:'+rgb('@'+k),title:n,ariaLabel:n,className:k==r?'on':'',onclick(){pose('@'+k+(p&&role?':'+p:''))}}))),
     ...(role?[el('div',{className:'cur'},nomRole('@'+r),el('input',{type:'range',min:2,max:100,value:p||100,ariaLabel:'Intensité',oninput(e){val='@'+r+(e.target.value<100?':'+e.target.value:'');cb(val);e.target.nextSibling.textContent=T(e.target.value+' %')}}),el('output',{textContent:(p||100)+' %',style:'width:46px'}))]:[]),
     el('em',{textContent:'Fixe, pour tous les vaisseaux'}),
     el('div',{className:'pal'},...PAL.map(c=>el('button',{style:'background:'+c,ariaLabel:c,className:c==val?'on':'',onclick(){pose(c)}}))),
     el('div',{className:'l'},el('input',{type:'color',value:rgb(val)||'#ffffff',ariaLabel:'Autre couleur',oninput(e){val=e.target.value;cb(val)}}),'Autre couleur',el('button',{textContent:'Fermer',style:'margin-left:auto',onclick(){P.remove()}})))}
  rendre();document.body.append(P);const a=ancre.getBoundingClientRect(),b=P.getBoundingClientRect();
  P.style.left=Math.max(8,Math.min(a.left,innerWidth-b.width-8))+'px';P.style.top=(a.bottom+b.height+8>innerHeight?a.top-b.height-6:a.bottom+6)+'px'}
/* Enregistrement et annulation */
/* Toute réponse est lue jusqu'au bout. Sinon le navigateur garde 2 Mo ouverts pour chacune, et au bout
   de mille la page ne peut plus rien demander (plantage des versions 0.9.0 et précédentes). */
let sourd=0;
async function demander(u,o={},ms=4000){let r,texte;try{r=await fetch(u,{headers:H,...(ms?{signal:AbortSignal.timeout(ms)}:{}),...o});texte=await r.text()}catch(e){sourd++;throw e}
  sourd=0;return{ok:r.ok,texte}}
const poster=(u,b)=>demander(u,{method:'POST',body:JSON.stringify(b)});
/* Le moteur répond-il encore à cette page ? Sinon l'application rouvre la fenêtre. */
setInterval(()=>demander('/qui').catch(()=>{if(sourd>2&&window.starled){sourd=0;window.starled.incident('sourde')}}),3000);
let filePut=Promise.resolve(),geste=0,gesteVu=-1;
// Un curseur qu'on fait glisser, un nom qu'on tape : un seul geste, donc un seul « Annuler ».
addEventListener('pointerdown',()=>geste++,true);addEventListener('focusin',()=>geste++,true);addEventListener('keydown',e=>{if(!/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName))geste++},true);
function garder(){clearTimeout(minut);minut=0;return filePut=filePut.then(envoyer)}
async function envoyer(){const t=JSON.stringify(cfg);if(t==sauve)return;
  try{const r=await demander('/config',{method:'PUT',body:t});
    if(r.ok){if(geste!=gesteVu){passe.push(sauve);if(passe.length>60)passe.shift()}gesteVu=geste;sauve=t;msg='Appliqué'}else msg='Refusé : '+r.texte}
  catch{msg='Outil arrêté'}
  $('undo').disabled=!passe.length;etat();relancer();clearTimeout(envoyer.m);if(msg=='Appliqué')envoyer.m=setTimeout(()=>{if(msg=='Appliqué'){msg='';etat()}},1200)}
function enreg(){minut||=setTimeout(garder,50)}
async function annuler(){await garder();if(!passe.length)return;const t=passe.pop();gesteVu=-1;
  const nom=sel&&sel.nom,i=an&&an.id;cfg=JSON.parse(t);
  await demander('/config',{method:'PUT',body:t}).catch(()=>{});sauve=t;$('undo').disabled=!passe.length;
  bpRetrouver();sel=cfg.regles.find(r=>r.nom==nom&&r.page==page)||duPage()[0]||null;an=cfg.animations.find(a=>a.id==i)||cfg.animations[0]||null;et=Math.min(et,an?an.etapes.length-1:0);tout()}
async function essai(r){tester(false);await garder();return poster('/essai',{regle:r})}
/* L'interface prend la couleur du constructeur du vaisseau, éclaircie s'il le faut pour rester lisible. */
function accent(){let v=[1,3,5].map(i=>parseInt(rgb('@base').substr(i,2),16));const lum=v=>.2126*v[0]+.7152*v[1]+.0722*v[2];
  for(let i=0;i<20&&lum(v)<150;i++)v=v.map(x=>Math.round(x+(255-x)*.12));document.documentElement.style.setProperty('--ac','rgb('+v.join()+')')}
function etat(){const st=(F.sticks||[]).filter(Boolean).map(T),e=T(F.erreur)||st.join(', '),m=msg&&msg!='Appliqué';
  $('st').textContent=T(msg)||(st.length?T('Sticks : '+e):e)||T(enTest?'Test en continu, le jeu est masqué':F.simu?'Jeu simulé':F.relie?T('Relié au jeu')+((F.etats||[]).includes('aux_commandes')?', '+F.vaisseau:''):'En attente du jeu');
  $('st').className=m||e&&!msg?'err':msg||F.relie?'ok':'';$('st').title=$('st').textContent}
function nav(){$('nav').replaceChildren(...VUES.map(v=>el('button',{textContent:v,className:v==vue?'on':'',onclick(){aller(v)}})));document.body.dataset.v=vue}
const choix=(v,o,f)=>{const s=el('select',{onchange(){f(s.value)}},...o);s.value=v;return s};
const opt=(v,t)=>el('option',{value:v,textContent:t}),tit=t=>el('h2',{textContent:t});
function curseur(v,min,max,pas,txt,f){txt=(f=>x=>T(''+f(x)))(txt);const o=el('output',{textContent:txt(v)});
  return el('div',{className:'cur'},el('input',{type:'range',min,max,step:pas,value:v,oninput(e){const x=+e.target.value;o.textContent=txt(x);f(x);enreg()}}),o)}
/* ---------- Effets ---------- */
const duPage=()=>cfg.regles.filter(r=>r.page==page).sort((a,b)=>b.priorite-a.priorite);
const parP=()=>Math.max(4,Math.floor(($('Effets').clientHeight-140)/34));
const bande=cs=>{cs=cs.map(c=>rgb(c));return cs.length>1?'linear-gradient(90deg,'+cs.join()+')':cs[0]};
const coulDe=r=>{const a=persoDe(r);if(!a)return r.couleurs;const s=[...new Set(a.etapes.flatMap(e=>[...e.g,...e.d]).filter(c=>c&&c!='#000000'))];return s.length?s.filter((_,i)=>i%Math.ceil(s.length/6)==0):['#000000']};
function liste(){
  $('cat').replaceChildren(...C.pages.map(p=>el('button',{textContent:p,className:p==page?'on':'',onclick(){page=p;dec=0;sel=duPage()[0]||null;liste();edit()}})));
  const l=duPage(),n=parP();dec=Math.max(0,Math.min(dec,Math.floor((l.length-1)/n)*n));
  $('rs').replaceChildren(...l.slice(dec,dec+n).map(r=>{
    const d=el('div',{className:'r'+(r==sel?' sel':'')+(r.actif?'':' off'),tabIndex:0,onclick(){sel=r;liste();edit()},onkeydown(e){if(e.key=='Enter'&&e.target==d)d.click()}},
      el('input',{type:'checkbox',checked:r.actif,ariaLabel:'Activer '+r.nom,onclick(e){e.stopPropagation();r.actif=e.target.checked;enreg();liste()}}),
      el('span',{textContent:r.nom}),el('div',{className:'band',style:'background:'+bande(coulDe(r))}),
      el('button',{textContent:'Essayer',onclick(e){e.stopPropagation();essai(r)}}));
    d.r=r;return d}));
  $('av').hidden=$('ap').hidden=l.length<=n;surligne()}
function surligne(){const e=F.effets||[];for(const d of $('rs').children)d.classList.toggle('joue',d.r.actif&&(d.r.quand!='toujours'||!!d.r.si?.length)&&e.includes('regle:'+d.r.nom))}
const ledsDe=z=>new Set(z.flatMap(x=>x.startsWith('led:')?[+x.slice(4)]:(C.zones.find(c=>c[0]==x)||[,,[]])[2]));
function zonesDe(s,touche){const z=[],reste=new Set(s);for(const n of TOUT){const l=C.zones.find(c=>c[0]==n)[2];if(l.every(x=>s.has(x))){z.push(n);l.forEach(x=>reste.delete(x))}}
  return[...z,...[...reste].sort((a,b)=>a-b).map(x=>'led:'+x),...(touche?['touche']:[])]}
/* Groupes, puis les huit boutons un par un. Double-clic : garder seulement celui-là. */
let dernierClic=['',0];
function choixLeds(s,t,pose){const B=(id,x,ls,c='z')=>{const o=id=='touche'?t:ls.every(a=>s.has(a));return el('button',{textContent:x,className:c+(o?' on':''),title:'Double-clic : seulement celui-là',onclick(){
    const d=dernierClic[0]==id&&Date.now()-dernierClic[1]<400;dernierClic=[id,Date.now()];if(d)return pose(new Set(ls),id=='touche');if(id=='touche')return pose(s,!t);
    const n=new Set(s);ls.forEach(a=>o?n.delete(a):n.add(a));pose(n,t)}})};
  return[el('div',{className:'l'},...C.zones.map(([z,x,ls])=>B(z,x,ls))),el('div',{className:'seuls',role:'group',ariaLabel:'Boutons un par un'},...Object.entries(Z.b).sort((a,b)=>a[1][2]-b[1][2]).map(([l,b])=>B('led:'+l,''+b[2],[+l])))]}
/* Conditions : « etat:… », « bouton:cote:n », « effet:regle:Nom », « effet:bp:id », avec « ! » pour le contraire. */
/* 101 à 104 : le chapeau, vu comme quatre boutons (src/entrees.rs). */
const nomBouton=(c,n)=>T(c=='gauche'?'Gauche':'Droite')+' '+(n>100?T(['chapeau haut','chapeau droite','chapeau bas','chapeau gauche'][n-101]||''):n),nomEffet=x=>x.startsWith('bp:')?cfg.blueprints.find(b=>'bp:'+b.id==x)?.nom:cfg.regles.find(r=>'regle:'+r.nom==x)?.nom;
function nomCondition(c){const non=c[0]=='!',[s,...x]=(non?c.slice(1):c).split(':');
  const n=s=='etat'?T(lib(x[0])):s=='bouton'?T('Bouton')+' '+nomBouton(...x):(n=>n?T(n):T('Effet supprimé'))(nomEffet(x.join(':')));return non?T('Pas : '+n):n}
/* Effets et blueprints à choisir, sauf celui qu'on modifie. */
const choixEffets=(sauf,pre='')=>[['Effets',cfg.regles.filter(r=>r!=sauf).map(r=>opt(pre+'regle:'+r.nom,r.nom))],['Blueprints',cfg.blueprints.filter(b=>b!=sauf).map(b=>opt(pre+'bp:'+b.id,b.nom))]].filter(x=>x[1].length).map(([label,l])=>el('optgroup',{label},...l));
/* Un effet renommé garde ses liens. */
function renomme(avant,r){if(avant==r.nom||cfg.regles.some(x=>x.nom==avant))return;const a='regle:'+avant,b='regle:'+r.nom;
  for(const x of cfg.regles)if(x.si)x.si=x.si.map(c=>c=='effet:'+a?'effet:'+b:c=='!effet:'+a?'!effet:'+b:c);
  for(const p of cfg.blueprints)for(const n of p.noeuds)if(n.t=='encours'&&n.p.effet==a)n.p.effet=b;
  for(const p of cfg.presets)if(a in p.effets){p.effets[b]=p.effets[a];delete p.effets[a]}enreg()}
function conditions(r){const si=r.si||[],pose=l=>{r.si=l;enreg();liste();edit()};
  return el('div',{className:'l conds'},...si.map((c,i)=>el('span',{className:'cond'+(c[0]=='!'?' non':'')},
      el('button',{textContent:nomCondition(c),title:'Clique pour demander le contraire',onclick(){pose(si.map((x,j)=>j==i?(x[0]=='!'?x.slice(1):'!'+x):x))}}),
      el('button',{textContent:'×',ariaLabel:'Retirer cette condition',onclick(){pose(si.filter((_,j)=>j!=i))}}))),
    ...(si.length<4?[el('button',{className:'z',textContent:'+ Condition',onclick(e){nouvelleCondition(e.currentTarget,r,c=>{if(!si.includes(c))pose([...si,c])})}})]:[]))}
function nouvelleCondition(ancre,r,cb){document.querySelector('.pop')?.remove();
  const P=el('div',{className:'pop',role:'dialog'}),fini=c=>{P.remove();if(c)cb(c)},vide=()=>opt('','Choisir…');
  P.append(el('em',{textContent:'Je tiens ce bouton du joystick'}),el('button',{textContent:'Apprendre',onclick(e){e.currentTarget.textContent=T('Appuie sur le joystick…');e.currentTarget.classList.add('on');apprBp=([c,n])=>{if(P.isConnected)fini('bouton:'+c+':'+n)}}}),
    el('em',{textContent:'Cet effet est en train de jouer'}),choix('',[vide(),...choixEffets(r,'effet:')],fini),
    el('em',{textContent:'Le jeu est dans cet état'}),choix('',[vide(),...C.signaux.filter(s=>s[1]=='e'&&s[0]!='toujours').map(s=>opt('etat:'+s[0],s[2]))],fini));
  document.body.append(P);bpPoser(P,ancre.getBoundingClientRect())}
const suitValeur=a=>['jauge','remplissage','degrade','rebours'].includes(a),REPETE=['respiration','clignote','impulsion','coeur','rotation','helice','defilement','convergence','balancier','alterne','etincelles'];
function edit(){relancer();
  const r=sel,E=$('ed');if(!r){E.replaceChildren(el('p',{style:'grid-column:1/3',textContent:'Aucun effet ici. Clique sur Nouvel effet pour en créer un.'}));return}
  const L=(t,x)=>[el('em',{textContent:t}),x],maj=(k,re)=>v=>{r[k]=v;enreg();liste();if(re)edit()};
  const ponct=gen(r.quand)=='p',A=persoDe(r);
  const auto=A?(r.quand=='tir'&&A.boucle?'un tour par coup':'normale'):r.quand=='tir'?'auto (arme)':r.anim=='coeur'?'auto (cœur)':'1 par s';
  const sg=g=>C.signaux.filter(s=>s[1]==g).map(s=>opt(s[0],s[2]));
  const s=ledsDe(r.zones),t=r.zones.includes('touche'),pose=(x,b)=>{const z=zonesDe(x,b);if(z.length)maj('zones',1)(z)};
  const carte=stick('',sv=>{sv.onclick=e=>{const l=e.target.dataset.l;if(l==null)return;const x=new Set(s);x.has(+l)?x.delete(+l):x.add(+l);pose(x,t)}});
  const cc=coulDe(r).find(c=>c!='#000000')||'#ffffff';for(let l=0;l<20;l++){carte.mettre(l,s.has(l)?cc:null)}
  const change=v=>{r.anim=v;const a=persoDe(r);if(suitValeur(v)&&!r.valeur)r.valeur=v=='rebours'?'rebours':'coque';if(!suitValeur(v)&&!a&&!REPETE.includes(v))r.valeur='';if(a){r.vitesse=0;if(ponct)r.duree=Math.min(60000,total(a))}enreg();liste();edit()};
  const ancien=r.nom;
  E.replaceChildren(
   ...L('Nom',el('input',{type:'text',value:T(r.nom),maxLength:40,ariaLabel:'Nom',oninput(e){r.nom=e.target.value;enreg();liste()},onchange(){renomme(ancien,r)}})),
   ...L('Quand',choix(r.quand,[el('optgroup',{label:'Évènements'},...sg('p')),el('optgroup',{label:'États'},...sg('e'))],v=>{r.quand=v;if(gen(v)=='p'&&!r.duree)r.duree=A?Math.min(60000,total(A)):600;enreg();liste();edit()})),
   ...L('Seulement si',conditions(r)),
   ...L('Animation',el('div',{className:'l',style:'flex-wrap:nowrap'},choix(r.anim,[...(cfg.animations.length?[el('optgroup',{label:'Mes animations'},...cfg.animations.map(a=>opt('perso:'+a.id,a.nom)))]:[]),el('optgroup',{label:'Prêtes à l’emploi'},...C.anims.map(a=>opt(...a)))],change),
     el('button',{textContent:A?'Modifier':'Personnaliser',title:A?'Ouvrir dans l’éditeur':'En faire une animation à toi, modifiable étape par étape',onclick(){A?ouvrir(A):personnaliser(r)}}))),
   ...(suitValeur(r.anim)||A||REPETE.includes(r.anim)?L(REPETE.includes(r.anim)?'Accélère avec':'Avance selon',choix(r.valeur,[...(A?[opt('','Le temps')]:REPETE.includes(r.anim)?[opt('','Rien, vitesse fixe')]:[]),...sg('v')],maj('valeur',1))):[]),
   ...L('Joystick',el('div',{className:'l'},...[['deux','Les deux'],['gauche','Gauche'],['droite','Droite']].map(([v,x])=>el('button',{textContent:x,className:'z'+(r.cote==v?' on':''),onclick(){maj('cote',1)(v)}})))),
   ...L('LED',el('div',{className:'carte'},carte.s,...choixLeds(s,t,pose))),
   ...(A?[]:L('Couleurs',el('div',{className:'l',style:'gap:12px'},...r.couleurs.map((c,i)=>el('div',{className:'c'},el('button',{className:'puce'+(c[0]=='@'?' role':''),style:'background:'+rgb(c),title:c[0]=='@'?nomRole(c)+' du constructeur':c,ariaLabel:'Couleur '+(i+1),onclick(e){const b=e.currentTarget;choisir(b,r.couleurs[i],v=>{r.couleurs[i]=v;b.style.background=rgb(v);b.classList.toggle('role',v[0]=='@');enreg();liste()})}}),...(r.couleurs.length>1?[el('button',{textContent:'×',ariaLabel:'Retirer la couleur '+(i+1),onclick(){r.couleurs.splice(i,1);enreg();liste();edit()}})]:[]))),
     ...(r.couleurs.length<6?[el('button',{textContent:'+',ariaLabel:'Ajouter une couleur',onclick(){r.couleurs.push('@base');enreg();liste();edit()}})]:[])))),
   ...(A&&r.valeur?[]:L('Vitesse',curseur(r.vitesse,0,A?5:15,.1,v=>v?(A?'× ':'')+(+v).toFixed(1).replace('.',VIRG)+(A?'':' par s'):auto,v=>r.vitesse=v))),
   ...L('Durée',curseur(r.duree,ponct?100:0,Math.max(5000,r.duree),50,v=>v?(v/1000).toFixed(2).replace('.',VIRG)+' s':'tant que ça dure',v=>r.duree=v)),
   ...L('Priorité',curseur(r.priorite,0,100,1,v=>v,v=>{r.priorite=v;liste()})),
   ...L('Rangé dans',choix(r.page,C.pages.map(p=>opt(p,p)),v=>{r.page=v;page=v;enreg();liste();edit()})),
   ...L('',el('div',{className:'l'},boutonTest(),
     el('button',{textContent:'Dupliquer',onclick(){const n=clone(r);n.nom=T(T(r.nom)+' (copie)').slice(0,40);cfg.regles.push(n);sel=n;enreg();liste();edit()}}),
     ...(ori.regles.some(o=>o.nom==r.nom)?[el('button',{textContent:'D’origine',title:'Remettre cet effet comme au départ',onclick(){delete r.si;Object.assign(r,clone(ori.regles.find(o=>o.nom==r.nom)));page=r.page;enreg();liste();edit()}})]:[]),
     el('button',{textContent:'Supprimer',onclick(){cfg.regles=cfg.regles.filter(x=>x!=r);sel=duPage()[0]||null;enreg();liste();edit()}}))))}
/* ---------- Animations ---------- */
function nomLibre(n){n=n.slice(0,34);let x=n,i=2;while(cfg.animations.some(a=>a.nom==x))x=n+' '+i++;return x}
function ouvrir(a){an=a;et=0;aller('Animations')}
async function convertir(r){return JSON.parse((await poster('/convertir',r)).texte)}
async function personnaliser(r){const av=r.anim,a=await convertir(r);a.id=neufId();a.nom=nomLibre(T(r.nom));cfg.animations.push(a);
  r.anim='perso:'+a.id;r.vitesse=0;if(!['jauge','remplissage','degrade'].includes(av))r.valeur='';enreg();ouvrir(a)}
const nue=()=>({ms:200,fondu:true,g:Array(20).fill('#000000'),d:Array(20).fill('#000000')});
async function creer(v){let a;if(!v)return;
  if(v=='vide')a={nom:'Mon animation',boucle:true,etapes:[nue()]};
  else a=await convertir({nom:C.anims.find(x=>x[0]==v)[1],page,actif:true,quand:'perso1',valeur:'',anim:v,cote:'deux',zones:TOUT,couleurs:v=='explosion'?['#ffffff','#ffc040','#ff3000','#300000']:['@accent1','@base:15'],vitesse:0,duree:1500,priorite:50});
  a.id=neufId();a.nom=nomLibre(T(a.nom));cfg.animations.push(a);enreg();ouvrir(a)}
let enVol=false,aEnvoyer;
async function montrerEtape(){ // garde l'étape affichée sur les vrais sticks
  aEnvoyer=vue=='Animations'&&an&&Date.now()-actif<90000?an.etapes[et]:null;if(enVol)return;enVol=true;
  while(aEnvoyer!==undefined){const x=aEnvoyer;aEnvoyer=undefined;try{await poster('/etape',x)}catch{}}enVol=false}
let D=[];
function dessine(){if(!an||joue)return;const e=an.etapes[et];'gd'.split('').forEach((k,i)=>e[k].forEach((c,l)=>D[i].mettre(l,c)))}
function change(){enreg();dessine();frise();montrerEtape()}
function peindre(i,l,c=outil){const e=an.etapes[et];e['gd'[i]][l]=c;if(jumeau)e['gd'[1-i]][l]=c}
function surStick(i){return s=>{const f=e=>{const l=e.target.dataset&&e.target.dataset.l;if(l==null||!an)return;peindre(i,+l);change()};
  s.onpointerdown=e=>{if(e.button==2)return;if(e.target.hasPointerCapture(e.pointerId))e.target.releasePointerCapture(e.pointerId);f(e)};s.onpointerover=e=>{if(e.buttons==1)f(e)};
  s.oncontextmenu=e=>{e.preventDefault();const l=e.target.dataset.l;if(l!=null&&an){outil=an.etapes[et]['gd'[i]][l];outils()}}}}
const moy=(e,ls)=>{const c=ls.flatMap(l=>[rgb(e.g[l]),rgb(e.d[l])]).filter(Boolean);if(!c.length)return null;
  return'rgb('+[1,3,5].map(k=>Math.round(c.reduce((s,x)=>s+parseInt(x.substr(k,2),16),0)/c.length))+')'};
function frise(){const Fz=$('frise');if(!an){Fz.replaceChildren();return}
  Fz.className=an.etapes.length>14?'serre':'';
  Fz.replaceChildren(...an.etapes.map((e,i)=>el('button',{className:i==et?'on':'',ariaLabel:'Étape '+(i+1),title:'Étape '+(i+1)+', '+e.ms+' ms',onclick(){et=i;anim()}},
    ...[[0],[15,4,5],[14,6],[11,12,13],[16,17,18,19,7,8,9,10],[1,2,3]].map(z=>{const m=moy(e,z);return el('i',m?{style:'background:'+m}:{className:'vide'})}),el('small',{textContent:e.ms}))))}
/* ---------- Test en continu ---------- */
/* Tant qu'il tourne, chaque modification part vers les sticks sans repartir de zéro. */
let enTest=false,testEnVol=false,testEncore=false;
const regleTest=()=>vue=='Effets'?sel:vue=='Animations'&&an?{nom:'essai',page:'Combat',actif:true,quand:'toujours',valeur:'',anim:'perso:'+an.id,cote:'deux',zones:TOUT,couleurs:['#ffffff'],vitesse:1,duree:an.boucle?0:Math.min(60000,total(an)),priorite:100}:null;
async function relancer(){if(!enTest)return;if(vue=='Blueprints')return bpSuivre();if(testEnVol){testEncore=true;return}testEnVol=true;
  do{testEncore=false;if(minut)await garder();const r=regleTest();if(enTest)try{await poster('/essai',r?{regle:r,continu:true}:null)}catch{}}while(testEncore);testEnVol=false}
function tester(oui){if(enTest==oui)return;enTest=oui;joue=oui&&vue=='Animations';if(oui)relancer();else{poster('/essai',null).catch(()=>{});if(vue=='Blueprints')bpSuivre()}
  if(vue=='Effets')edit();if(vue=='Animations'){barre();dessine();montrerEtape()}if(vue=='Blueprints'){bpBarre();bpInfo()}etat()}
const boutonTest=()=>el('button',{textContent:enTest?'Arrêter le test':'Tester en continu',className:enTest?'essai':'on',title:'Fait tourner en boucle sur les joysticks, sans le jeu. Tes modifications se voient aussitôt.',onclick(){tester(!enTest)}});
function insere(l){const p=60-an.etapes.length;if(p<=0)return;an.etapes.splice(et+1,0,...l.slice(0,p));et=Math.min(an.etapes.length-1,et+1);anim();enreg()}
function tourne2(sens){const b=an.etapes[et];insere([...Array(7)].map((_,k)=>{const e=clone(b);for(const c of'gd')AN.forEach((l,i)=>e[c][AN[(i+sens*(k+1)+16)%8]]=b[c][l]);return e}))}
function barre(){const B=$('barre');if(!an){B.replaceChildren();return}
  const u=cfg.regles.filter(r=>r.anim=='perso:'+an.id);
  B.replaceChildren(el('input',{type:'text',value:an.nom,maxLength:40,ariaLabel:'Nom de l’animation',style:'width:210px;font-weight:600',oninput(e){an.nom=e.target.value;enreg();lesAnims()}}),
   boutonTest(),
   el('label',{className:'l'},el('input',{type:'checkbox',checked:an.boucle,onchange(e){an.boucle=e.target.checked;enreg()}}),'En boucle'),
   el('span',{style:'color:var(--g);margin-left:auto',textContent:(total(an)/1000).toFixed(2).replace('.',VIRG)+' s, '+(u.length?u.length+(u.length>1?' effets l’utilisent':' effet l’utilise'):'pas encore utilisée')}),
   el('button',{textContent:u.length?'Voir l’effet':'Créer un effet avec',onclick(){if(u.length)sel=u[0];else{sel={nom:an.nom,page,actif:true,quand:'perso1',valeur:'',anim:'perso:'+an.id,cote:'deux',zones:[...TOUT],couleurs:['#ffffff'],vitesse:0,duree:0,priorite:85};cfg.regles.push(sel);enreg()}page=sel.page;aller('Effets')}}))}
function lesAnims(){$('ans').replaceChildren(...(cfg.animations.length?cfg.animations.map(a=>el('button',{className:'an'+(a==an?' on':''),textContent:a.nom,onclick(){an=a;et=0;anim()}})):[el('p',{textContent:'Tu n’en as pas encore. Pars d’une page vide ou d’une animation toute prête avec le menu ci-dessous.'})]))}
function boutonsEtape(){const n=an?an.etapes.length:0,B=(t,f,ok=true,x='')=>el('button',{textContent:t,disabled:!an||!ok,title:x,onclick(){f()}});
  const bouge=d=>{const[e]=an.etapes.splice(et,1);et+=d;an.etapes.splice(et,0,e);anim();enreg()};
  $('etapes').replaceChildren(B('Ajouter une étape',()=>insere([clone(an.etapes[et])]),n<60,'Copie l’étape choisie'),B('Supprimer',()=>{an.etapes.splice(et,1);et=Math.max(0,et-1);anim();enreg()},n>1),B('‹ Reculer',()=>bouge(-1),et>0),B('Avancer ›',()=>bouge(1),et<n-1),
   B('Copier',()=>{copie=clone(an.etapes[et]);anim()}),B('Coller',()=>insere([clone(copie)]),!!copie&&n<60),
   el('span',{style:'color:var(--g);margin-left:auto',textContent:an?'Étape '+(et+1)+' sur '+n:''}))}
function outils(){const O=$('outils');if(!an){O.replaceChildren(tit('Crée tes animations'),el('p',{textContent:'Une animation est une suite d’étapes. Sur chaque étape, tu peins les LED de la couleur que tu veux ; tes vrais joysticks les montrent en même temps.'}));return}
  const e=an.etapes[et],B=(t,f,o={})=>el('button',{textContent:t,onclick(){f()},...o});
  const rempl=ls=>()=>{ls.forEach(l=>{e.g[l]=outil;e.d[l]=outil});change()};
  O.replaceChildren(tit('Couleur du constructeur'),
   el('div',{className:'pal'},...C.roles.slice(0,10).map(([k,n])=>el('button',{style:'background:'+rgb('@'+k),title:n+', suit le vaisseau',ariaLabel:n,className:outil&&outil.split(':')[0]=='@'+k?'on':'',onclick(){outil='@'+k;outils()}}))),
   ...(outil&&outil[0]=='@'?[curseur(+(outil.split(':')[1]||100),2,100,1,v=>v+' %',v=>outil=outil.split(':')[0]+(v<100?':'+v:''))]:[]),
   tit('Couleur fixe'),
   el('div',{className:'pal'},...PAL.map(c=>el('button',{style:'background:'+c,className:c==outil?'on':'',ariaLabel:c=='#000000'?'Éteint':c,title:c=='#000000'?'Éteint':c,onclick(){outil=c;outils()}}))),
   el('div',{className:'l'},el('input',{type:'color',value:rgb(outil)||'#ffffff',ariaLabel:'Autre couleur',oninput(x){outil=x.target.value},onchange(){outils()}}),
     el('button',{textContent:'Transparent',title:'Laisse voir les effets moins prioritaires',className:outil===null?'on':'vide',onclick(){outil=null;outils()}})),
   el('label',{className:'l'},el('input',{type:'checkbox',checked:jumeau,onchange(x){jumeau=x.target.checked}}),'Peindre les deux sticks'),
   tit('Remplir'),el('div',{className:'deux'},B('Tout',rempl([...Array(20).keys()])),...['pouce','logo','anneau','boutons_gauche','boutons_droite'].map(z=>{const c=C.zones.find(x=>x[0]==z);return B(c[1],rempl(c[2]))})),
   tit('Cette étape'),curseur(e.ms,20,2000,10,v=>v+' ms',v=>{e.ms=v;frise()}),
   el('div',{className:'deux'},B('Passage net',()=>{e.fondu=false;outils();enreg()},{className:e.fondu?'':'on'}),B('Fondu',()=>{e.fondu=true;outils();enreg()},{className:e.fondu?'on':''})),
   B('Même durée partout',()=>{an.etapes.forEach(x=>{x.ms=e.ms;x.fondu=e.fondu});anim();enreg()},{title:'Applique durée et passage à toutes les étapes'}),
   tit('Générer'),el('div',{className:'deux'},B('Tourner ↻',()=>tourne2(1),{title:'Ajoute 7 étapes où l’anneau tourne'}),B('Tourner ↺',()=>tourne2(-1)),
     B('Aller-retour',()=>{const r=clone(an.etapes).slice(1,-1).reverse();an.etapes.push(...r.slice(0,60-an.etapes.length));anim();enreg()}),B('Inverser',()=>{an.etapes.reverse();anim();enreg()})),
   el('div',{className:'deux',style:'margin-top:8px'},B('Dupliquer',()=>{const a=clone(an);a.id=neufId();a.nom=nomLibre(an.nom);cfg.animations.push(a);an=a;anim();enreg()}),
     B('Supprimer',()=>{const u=cfg.regles.filter(r=>r.anim=='perso:'+an.id);u.forEach(r=>{const o=ori.regles.find(x=>x.nom==r.nom);if(o)Object.assign(r,{anim:o.anim,valeur:o.valeur,vitesse:o.vitesse,duree:o.duree});else{r.anim='fixe';r.valeur=''}});cfg.blueprints.forEach(b=>b.noeuds.forEach(n=>{if(n.p.anim=='perso:'+an.id)n.p.anim='fixe'}));
       cfg.animations=cfg.animations.filter(a=>a!=an);an=cfg.animations[0]||null;et=0;enreg();anim()},{ariaLabel:'Supprimer l’animation',title:'Supprimer l’animation (Annuler la rend)'})))}
function anim(){relancer();lesAnims();barre();frise();boutonsEtape();outils();$('v2').style.visibility=an?'':'hidden';dessine();montrerEtape()}
/* ---------- Constructeurs ---------- */
function marques(){const auto=cfg.constructeur=='auto';mq||=codeActif();
  $('mqs').replaceChildren(el('button',{className:'mq'+(auto?' on':''),style:'margin-bottom:7px;grid-template-columns:1fr',onclick(){cfg.constructeur='auto';mq=F.marque||mq;enreg();marques()}},el('span',{textContent:'Automatique, selon le vaisseau'})),
   ...C.marques.map(m=>{const p=palDe(m.code);return el('button',{className:'mq'+(m.code==mq?' on':''),onclick(){mq=m.code;marques()}},el('span',{textContent:m.nom}),el('i',{style:`background:linear-gradient(90deg,${p.lumiere} 0 34%,${p.lumiere2} 34% 56%,${p.base} 56% 78%,${p.accent1} 78%)`}))}));
  const p=palDe(mq),m=marque(mq),x=cfg.palettes[mq]||{};$('mqn').textContent=T(m.nom);
  V.Constructeurs.forEach(s=>{for(let l=0;l<20;l++)s.mettre(l,l<4?p.lumiere:AN.includes(l)?p.base:l>=16?p.lumiere:p.accent1)});
  $('mqr').replaceChildren(tit('Esprit'),el('p',{textContent:m.esprit}),el('p',{textContent:'Animation : '+C.anims.find(a=>a[0]==m.signature)[1]+'. Mise en route : '+C.anims.find(a=>a[0]==m.entree)[1]+'.'}),tit('Couleurs'),
   el('div',{className:'duo'},...C.roles.map(([k,n])=>el('div',{className:'t',style:'grid-template-columns:minmax(0,1fr) auto auto;gap:7px;min-height:42px'},el('span',{textContent:n}),el('input',{type:'color',value:p[k],ariaLabel:n,oninput(e){(cfg.palettes[mq]||={})[k]=e.target.value;enreg()},onchange(){marques()}}),
     x[k]?el('button',{textContent:'↺',title:'Couleur d’origine',ariaLabel:'Couleur d’origine',style:'padding:4px 8px',onclick(){delete x[k];if(!Object.keys(x).length)delete cfg.palettes[mq];enreg();marques()}}):el('span')))),
   el('div',{className:'l bas'},el('button',{className:'on',textContent:'Essayer ce cockpit',onclick(){const c=CLASSES[mq]||mq+'_Test';if(cfg.constructeur!='auto'){cfg.constructeur='auto';enreg()}aller('Test');S.classe=c;stop();demarre()}}),
    el('button',{textContent:cfg.constructeur==mq?'Toujours utilisé':'Toujours utiliser celui-ci',className:cfg.constructeur==mq?'on':'',onclick(){cfg.constructeur=cfg.constructeur==mq?'auto':mq;enreg();marques()}})))}
const CLASSES={DRAK2:'DRAK_Vulture',ESPR:'ESPR_Talon',RSI2:'RSI_Perseus',ORIG2:'ORIG_m60',MRAI1:'MISC_Razor'};
const demarre=()=>jouer('Cockpit',[['montée à bord',()=>{const c=S.classe;met({...S0(),classe:c,vaisseau:true})},3300],['allumage',()=>met({allume:true}),3000],['en vol',()=>met({vitesse:180}),1500],['passage en NAV',()=>met({mode:1,vitesse:700}),200]]);
/* ---------- Réglages ---------- */
function general(){
  $('g1').replaceChildren(tit('Boutons suivis'),el('p',{textContent:'Clique sur Apprendre, puis appuie sur le bouton du joystick. L’outil regarde tes boutons, il n’appuie jamais à ta place.'}),
    ...C.touches.map(t=>{const l=cfg.touches[t]||=[];return el('div',{className:'t'},el('span',{textContent:NT[t]}),
      el('div',{className:'l'},...l.map((b,i)=>el('button',{title:'Retirer',textContent:nomBouton(...b)+' ×',onclick(){l.splice(i,1);enreg();general()}}))),
      el('button',{textContent:appr==t?'Appuie…':'Apprendre',className:appr==t?'on':'',onclick(){appr=appr==t?null:t;general()}}))}));
  const ph=el('input',{type:'password',placeholder:'Colle la phrase ici',ariaLabel:'Phrase secrète',autocomplete:'off',onkeydown(e){if(e.key=='Enter')bp2.click()}}),dit=el('p',{style:'margin:8px 0 0'}),
    bp2=el('button',{textContent:'Relier',onclick:async()=>{if(!ph.value.trim())return;const r=await demander('/phrase',{method:'PUT',body:ph.value});if(r.ok)ph.value='';dit.textContent=T(r.ok?'Enregistrée, la liaison redémarre.':r.texte)}});
  $('g1').append(el('h2',{style:'margin-top:22px',textContent:'Liaison avec Star Citizen'}),el('p',{textContent:'La phrase secrète est dans le jeu : Options, Comms, FOIP, VR. Elle reste sur ce PC. À refaire seulement si tu la changes.'}),el('div',{className:'l',style:'flex-wrap:nowrap'},ph,bp2),dit);
  $('g2').replaceChildren(tit('Général'),
    el('div',{className:'t',style:'grid-template-columns:140px 1fr'},'Langue',choix(cfg.langue,[opt('auto','Automatique'),...Object.entries(LANGUES).map(l=>opt(...l))],async v=>{cfg.langue=v;await garder();location.reload()})),
    el('div',{className:'t',style:'grid-template-columns:140px 1fr'},'Luminosité',curseur(cfg.luminosite,0,1,.05,v=>Math.round(v*100)+' %',v=>cfg.luminosite=v)),
    el('div',{className:'t',style:'grid-template-columns:140px 1fr'},'Autodestruction',curseur(cfg.autodestruction_s,5,120,1,v=>v+' s',v=>cfg.autodestruction_s=v)),
    el('div',{className:'t',style:'grid-template-columns:140px 1fr'},'Appui pour armer',curseur(cfg.autodestruction_appui_ms,0,4000,100,v=>(v/1000).toFixed(1).replace('.',VIRG)+' s',v=>cfg.autodestruction_appui_ms=v)),
    el('div',{className:'t',style:'grid-template-columns:140px 1fr'},'Teintes des LED',curseur(cfg.teinte,1,4,.1,v=>v==1?'brutes':'× '+(+v).toFixed(1).replace('.',VIRG),v=>cfg.teinte=v)),
    el('p',{style:'margin-top:8px',textContent:'Monte les teintes si les couleurs pastel paraissent blanches sur tes sticks. Le jeu n’annonce pas l’autodestruction : l’outil la déduit de ton bouton, et un second appui l’annule. Règle la durée sur celle affichée en jeu.'}),
    el('label',{className:'l',style:'margin-bottom:22px'},el('input',{type:'checkbox',checked:cfg.tir_arme_prete,onchange(e){cfg.tir_arme_prete=e.target.checked;enreg()}}),'Animer le tir seulement si une arme est prête'),
    el('div',{className:'t',style:'grid-template-columns:140px 1fr;margin-bottom:16px'},'Dossier du jeu',el('input',{type:'text',value:cfg.dossier_jeu,title:'Le dossier LIVE, qui contient Game.log.',ariaLabel:'Dossier du jeu',onchange(e){cfg.dossier_jeu=e.target.value;enreg()}})),
    tit('Sauvegarde'),el('div',{className:'l'},
     el('button',{textContent:'Exporter mes réglages',onclick(){const a=el('a',{href:URL.createObjectURL(new Blob([JSON.stringify(cfg,null,1)],{type:'application/json'})),download:'starled.json'});a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000)}}),
     el('button',{textContent:'Importer',onclick(){$('fic').click()}}),
     el('button',{textContent:'Remettre les effets d’origine',title:'Tes animations sont gardées ; Annuler revient en arrière',onclick(){if(confirm(T('Remplacer tous tes effets par ceux d’origine ? Tes animations sont gardées.'))){cfg.regles=clone(ori.regles);sel=null;enreg();general()}}})),
    el('div',{className:'l',style:'margin-top:24px'},el('h2',{style:'margin:0 auto 0 0',textContent:'Derniers évènements'}),...(window.starled?[el('button',{textContent:'Voir le journal',className:'z',title:'Le fichier où Starled note ses erreurs. Il reste sur ce PC.',onclick(){window.starled.journal()}}),el('button',{textContent:'Copier le rapport',className:'z',title:'Les 150 dernières lignes, sans ton nom d’utilisateur, à coller dans un message.',onclick(e){window.starled.journal('copier');e.target.textContent=T('Copié')}})]:[])),el('div',{className:'hist',id:'hist',textContent:hist.join('\n')||'Rien pour l’instant.'}),el('p',{style:'margin-top:auto',textContent:'Starled '+C.version+'. Outil indépendant et non officiel, ni approuvé ni pris en charge par Roberts Space Industries ou Cloud Imperium Games. Rien ne sort de ce PC.'}))}
$('fic').onchange=async e=>{const f=e.target.files[0];e.target.value='';if(!f)return;try{const n=JSON.parse(await f.text());if(!Array.isArray(n.regles)||!n.touches)throw 0;
  n.animations||=[];n.blueprints||=[];n.palettes||={};n.constructeur||='auto';n.teinte||=1.8;n.dossier_jeu=cfg.dossier_jeu;const av=cfg;cfg=n;await garder();if(sauve!=JSON.stringify(n))cfg=av;else{sel=null;an=cfg.animations[0]||null;et=0;bpRetrouver()}tout()}catch{msg='Ce fichier n’est pas une sauvegarde Starled';etat()}};
/* ---------- Test ---------- */
const S0=()=>({vaisseau:false,allume:false,mode:2,siege:3,coque:1,boucliers:[1,1,1,1],boucliers_coupes:false,leurres:50,brouilleurs:50,arme:'Laser Repeater',groupe:0,tir:false,a_sec:false,autodestruction:false,missile:false,proximite:false,boost:false,reserve:1,train:1,pose:false,decouple:false,hydrogene:1,oxygene:1,crime:0,argent:10000,qt:2,qt_charge:0,qt_calibration:0,qt_trajet:0,classe:'AEGS_Gladius',vitesse:0});
let S=S0(),file=Promise.resolve(),seq=0,scene='',adT=0;
const post=(u,b)=>file=file.then(()=>demander(u,{method:'POST',body:b})).catch(()=>{});
const evt=i=>post('/evt',i),dodo=ms=>new Promise(r=>setTimeout(r,ms));
function met(o){Object.assign(S,o);if(!S.vaisseau){const c=S;S=S0();S.crime=c.crime;S.classe=c.classe;S.argent=c.argent;S.oxygene=c.oxygene}
  clearTimeout(adT);if(S.autodestruction){const d=S.fin||=Date.now()+10000;adT=setTimeout(boum,d-Date.now())}else delete S.fin;
  const x={...S};delete x.fin;if(vue=='Test')post('/simu',JSON.stringify(x));test()}
async function boum(){evt('detruit');met({vaisseau:false,autodestruction:false})}
const touche=i=>{const b=[...S.boucliers],plein=!S.boucliers_coupes&&S.allume&&b[i]>0;if(plein){b[i]=Math.max(0,+(b[i]-.25).toFixed(2));met({boucliers:b})}else met({coque:Math.max(.05,+(S.coque-.15).toFixed(2))})};
async function saut(k=()=>true){
  for(let i=0;i<=20&&k();i++){met({mode:1,qt:3,qt_charge:Math.min(1,i/12),qt_calibration:i/20});await dodo(140)}
  await dodo(600);
  for(let i=0;i<=40&&k();i++){met({qt:4,qt_trajet:i/40});await dodo(130)}
  if(k()){met({qt:5,qt_charge:0,qt_calibration:0,qt_trajet:0});await dodo(1500);met({qt:2})}}
async function jouer(nom,etapes){const n=++seq,k=()=>n==seq&&vue=='Test';
  for(const[t,f,ms]of etapes){if(!k())return;scene=T(nom+' : '+t);await f(k);test();await dodo(ms)}
  if(k()){scene='';test()}}
const tourne=()=>jouer('Scène',[
 ['à pied, au repos',()=>met({...S0(),classe:S.classe}),2500],['montée à bord',()=>met({vaisseau:true}),3600],['allumage',()=>met({allume:true}),3200],
 ['décollage',()=>{met({pose:true});return dodo(900).then(()=>met({pose:false}))},1600],['boost',()=>met({boost:true,reserve:.6}),1500],
 ['saut quantum',async k=>{met({boost:false,reserve:1});await saut(k)},700],['passage en SCM',()=>met({mode:2}),1400],
 ['missile en approche',()=>met({missile:true}),1600],['leurre',()=>met({leurres:S.leurres-1}),1000],['on riposte',()=>met({missile:false,tir:true}),2500],
 ['bouclier avant touché',()=>{met({tir:false});touche(0)},900],['encore',()=>touche(0),700],['encore',()=>met({boucliers:[0,1,1,1]}),1200],
 ['coque touchée',()=>met({coque:.6}),1200],['coque critique',()=>met({coque:.18}),2200],
 ['autodestruction',()=>met({autodestruction:true}),10300],['explosion',()=>{},3200]]);
const stop=()=>{seq++;scene=''};
function test(){if(vue!='Test')return;
  const G=$('essais'),v=S.vaisseau,a=v&&S.allume;
  const B=(t,f,on,ok=true)=>el('button',{textContent:t,className:on?'on':'',disabled:!ok,onclick(){stop();f()}});
  const Q=(t,...b)=>el('fieldset',{},el('legend',{textContent:t}),el('div',{className:'l'},...b));
  const T=(t,k,ok=a)=>B(t,()=>met({[k]:!S[k]}),S[k],ok);
  const tir=el('button',{textContent:'Tirer (maintenir)',className:S.tir?'on':'',disabled:!a,id:'tir'});
  const go=x=>{if(S.tir!=x){stop();S.tir=x;const y={...S};delete y.fin;post('/simu',JSON.stringify(y));tir.className=x?'on':''}};
  tir.onpointerdown=e=>{go(true);try{tir.setPointerCapture(e.pointerId)}catch{}};tir.onpointerup=tir.onpointercancel=()=>go(false);
  tir.onkeydown=e=>{if(e.key==' '||e.key=='Enter'){e.preventDefault();go(true)}};tir.onkeyup=()=>go(false);tir.onblur=()=>go(false);
  const pc=x=>Math.round(x*100)+' %',f=document.activeElement?.textContent;
  G.replaceChildren(
   el('div',{className:'large l scene'},el('button',{id:'sc',className:scene?'on':'',textContent:scene?'Arrêter la scène':'Jouer une scène complète',onclick(){if(scene){stop();met({...S0(),classe:S.classe})}else tourne()}}),
     el('span',{textContent:scene||'Clique dans l’ordre : monter, allumer, puis ce que tu veux. Les joysticks réagissent en vrai.',style:'color:var(--g)'})),
   Q('Vaisseau',choix(C.marques.find(m=>(CLASSES[m.code]||m.code+'_Test')==S.classe)?.code||'AEGS',C.marques.map(m=>opt(m.code,m.nom)),v=>{stop();met({classe:CLASSES[v]||v+'_Test'})}),B('Au repos, à pied',()=>met({vaisseau:false}),!v),B('Monter à bord',()=>met({vaisseau:true}),false,!v),B('Mettre en marche',()=>met({allume:true}),false,v&&!S.allume),B('Éteindre',()=>met({allume:false}),false,a),B('Descendre',()=>met({vaisseau:false}),false,v)),
   Q('Mode de vol',...[[2,'SCM'],[1,'NAV'],[3,'Furtif']].map(([m,t])=>B(t,()=>met({mode:m,vitesse:m==1?700:180}),a&&S.mode==m,a))),
   Q('Siège',...[[3,'Combat'],[5,'Missiles'],[6,'Scan'],[7,'Minage'],[11,'Récupération']].map(([m,t])=>B(t,()=>met({siege:m}),a&&S.siege==m,a))),
   Q('Arme',tir,...[['Gatling','Gatling'],['Laser Repeater','Répéteur'],['Laser Cannon','Canon']].map(([m,t])=>B(t,()=>met({arme:m}),a&&S.arme==m,a)),T('Arme à sec','a_sec'),B('Changer de groupe',()=>met({groupe:S.groupe+1}),false,a)),
   Q('Impact sur le bouclier',...['avant','arrière','gauche','droit'].map((t,i)=>B(t[0].toUpperCase()+t.slice(1)+' '+pc(S.boucliers[i]),()=>touche(i),false,a)),T('Couper','boucliers_coupes')),
   Q('Coque',B('Toucher la coque',()=>met({coque:Math.max(.05,+(S.coque-.15).toFixed(2))}),false,v),B('Tout réparer',()=>met({coque:1,boucliers:[1,1,1,1]}),false,v),el('span',{textContent:pc(S.coque),style:'color:var(--g)'})),
   Q('Défense',T('Missile en approche','missile'),B('Leurre',()=>met({leurres:Math.max(0,S.leurres-5)}),false,a),B('Brouilleur',()=>met({brouilleurs:Math.max(0,S.brouilleurs-5)}),false,a)),
   Q('Vol',B('Boost',()=>met({boost:!S.boost,reserve:S.boost?1:.7}),S.boost,a),B('Train',async()=>{const s=S.train==3;met({train:s?4:2});await dodo(1800);met({train:s?1:3})},S.train==3,a),B(S.pose?'Décoller':'Se poser',()=>met({pose:!S.pose}),S.pose,a),T('Découplé','decouple')),
   Q('Quantum',B('Saut complet',()=>{const n=++seq;saut(()=>n==seq&&vue=='Test')},S.qt==3||S.qt==4,a)),
   Q('Alertes',T('Proximité','proximite'),B('Hydrogène bas',()=>met({hydrogene:S.hydrogene<.5?1:.1}),S.hydrogene<.5,a),B('Oxygène bas',()=>met({oxygene:S.oxygene<.5?1:.1}),S.oxygene<.5),B('Crimestat +1',()=>met({crime:S.crime+1})),B('Argent gagné',()=>met({argent:S.argent+500}))),
   Q('Autodestruction (10 s)',B(S.autodestruction?'Désarmer':'Armer',()=>met({autodestruction:!S.autodestruction}),S.autodestruction,a),B('Exploser maintenant',boum,false,v)),
   Q('Personnage',B('À terre',()=>evt('a_terre')),B('Mort',()=>evt('mort')),B('Réapparaître',()=>evt('reapparition'))));
  if(f)[...G.querySelectorAll('button')].find(b=>b.textContent==f)?.focus()}

/* ---------- Guide ---------- */
let gch='decouvrir',gbl='etat';
function guide(){const c=GUIDE.find(x=>x[0]==gch);
  $('gch').replaceChildren(...GUIDE.map(x=>el('button',{className:'an'+(x==c?' on':''),textContent:x[1],onclick(){gch=x[0];guide()}})));
  const def=l=>el('dl',{className:'gdef'},...l.flatMap(([a,b])=>[el('dt',{textContent:a}),el('dd',{textContent:b})]));
  $('gtx').replaceChildren(el('h2',{className:'gt',textContent:c[1]}),...c[2].map(([s,x,ex])=>
    s=='p'?el('p',{textContent:x}):s=='def'?def(x):s=='etapes'?el('ol',{className:'gpas'},...x.map(t=>el('li',{textContent:t}))):
    s=='prises'?el('dl',{className:'gdef'},...x.flatMap(([t,a,b])=>[el('dt',{},el('i',{className:'pin lie '+classe(t)}),a),el('dd',{textContent:b})])):
    s=='exemple'?el('div',{className:'l'},el('button',{className:'on',textContent:x,onclick(){aller('Blueprints');bpCreer(C.modeles.find(m=>m.nom==ex));tester(true)}})):guideBlocs()))}
function guideBlocs(){const g=genreDe(gbl),R=el('div',{className:'gblocs'}),
    prises=(t,l,vide)=>[el('h4',{textContent:t}),l.length?el('ul',{},...l.map(p=>el('li',{},el('i',{className:'pin lie '+classe(p[2])}),p[1]||{x:'Action',b:'Oui ou non',n:'Un nombre',c:'Une couleur'}[p[2]]))):el('p',{textContent:vide})];
  R.append(el('div',{className:'gliste'},...Object.keys(FAM).map(f=>el('section',{style:'--fa:'+FAM[f]},el('h4',{textContent:f}),el('div',{className:'l'},...C.genres.filter(x=>x.famille==f).map(x=>el('button',{className:'z'+(x==g?' on':''),textContent:x.nom,onclick(){gbl=x.id;guide()}})))))),
   el('div',{className:'gfiche',style:'--fa:'+FAM[g.famille]},el('h3',{textContent:g.nom}),el('p',{textContent:g.aide}),el('p',{className:'gex',textContent:'Exemple : '+T(EXEMPLES[g.id])}),
     ...(g.id=='note'?[]:[el('div',{className:'gprises'},el('div',{},...prises('Entrées',g.entrees,'Rien : ce bloc est un point de départ.')),el('div',{},...prises('Sorties',g.sorties,'Aucune : c\'est un point d\'arrivée.')))]),
     el('button',{textContent:'L\'utiliser dans un blueprint',style:'margin-top:auto',onclick(){aller('Blueprints');if(!bp)bpCreer(bpVide());const r=$('toile').getBoundingClientRect();bpAjoute(g.id,bpPoint(r.left+r.width/2-80,r.top+r.height/2-60));bpChange();bpInfo()}})));
  return R}

setInterval(()=>{if(vue=='Test'){
    if(Date.now()-actif>120000&&!scene)return aller('Effets'); // ne pas masquer le vrai jeu
    const x={...S};delete x.fin;post('/simu',JSON.stringify(x))}
  if(vue=='Joysticks')jySuivre();if(vue=='Animations')montrerEtape();if(vue=='Blueprints')bpSuivre();else relancer()},1000);
let pretOk;const pret=new Promise(r=>pretOk=r);
/* ---------- Application du bureau ---------- */
if(window.starled){document.body.classList.add('appli');$('quit').remove();
  const mj=el('button',{id:'mj',hidden:true,onclick(){window.starled.maj()}});$('undo').before(mj);
  const suivi=v=>{const t={dispo:`Mettre à jour (${v.version})`,charge:`Téléchargement : ${v.part} %`,installe:'Installation…',erreur:'Mise à jour : réessayer'}[v.etat];mj.hidden=!t;mj.textContent=T(t||'');mj.title=T(v.erreur);mj.disabled=v.etat==='charge'||v.etat==='installe'};
  const al=el('div',{id:'alerte',role:'alert',hidden:true}),alerter=t=>{al.hidden=!t;al.replaceChildren(el('span',{textContent:t}),el('button',{textContent:'Voir le journal',onclick(){window.starled.journal()}}),el('button',{textContent:'Copier le rapport',onclick(e){window.starled.journal('copier');e.target.textContent=T('Copié')}}),el('button',{textContent:'Fermer',onclick(){window.starled.incident('vu')}}))};
  document.body.append(al);window.starled.suivreIncident(alerter);
  window.starled.suivreMaj(suivi);window.starled.etat().then(x=>{suivi(x.maj);pret.then(()=>alerter(x.panne))});
  document.querySelector('header').append(el('div',{className:'fen'},...[['reduire','Réduire','M2 9h8'],['agrandir','Agrandir','M2.5 2.5h7v7h-7Z'],['fermer','Fermer (Starled reste dans la barre)','M2.5 2.5l7 7M9.500 2.500l-7 7']].map(([a,t,d])=>{const b=el('button',{className:'nu',title:t,ariaLabel:t,onclick(){window.starled.fenetre(a)}}),s=svg('svg',{viewBox:'0 0 12 12',width:12,height:12});s.append(svg('path',{d,fill:'none',stroke:'currentColor','stroke-width':1.3}));b.append(s);return b})))}
/* ---------- Commun ---------- */
function aller(v){if(v==vue)return tout();
  if(vue=='Test'){stop();clearTimeout(adT);S=S0();post('/simu','null')}
  if(enTest)tester(false);
  if(vue=='Blueprints')bpQuitter();
  apprBp=apprAxe=null;const av=vue;vue=v;if(av=='Animations')montrerEtape();if(v!='Réglages')appr=null;
  if(v=='Effets'&&!cfg.regles.includes(sel))sel=duPage()[0]||null;
  if(v=='Animations'&&!cfg.animations.includes(an)){an=cfg.animations[0]||null;et=0}
  document.querySelector('.pop')?.remove();tout();if(v=='Test')met(S0())}
function tout(){nav();accent();history.replaceState(0,'','#'+vue);({Effets(){liste();edit()},Blueprints:bpOuvrir,Presets:presets,Animations:anim,Constructeurs:marques,Test:test,Joysticks(){jyCle='';jySuivre();jyFlux()},'Réglages':general,Guide:guide})[vue]()}
let apprBp=null,apprAxe=null,V={},etaitRelie=false,vu1=false,avant=new Set();
function flux(){const s=new EventSource('/flux');
  s.onmessage=e=>{const am=F.marque;F=JSON.parse(e.data);if(!F.g)return;
    if(am!=F.marque)accent();if(am!=F.marque&&!document.querySelector('.pop')){if(vue=='Effets'){liste();if(!$('ed').contains(document.activeElement))edit()}if(vue=='Animations')anim()}
    if(F.relie&&!etaitRelie&&vue=='Test'&&vu1)aller('Effets'); // le jeu arrive : on lui rend les LED
    if(F.relie&&!etaitRelie)bpSeul=false;
    etaitRelie=F.relie;vu1=true;
    const cible=vue=='Test'?V.Test:vue=='Effets'||vue=='Blueprints'?V[vue]:vue=='Animations'&&joue?D:null;
    if(cible)'gd'.split('').forEach((k,i)=>F[k].forEach((c,l)=>cible[i].mettre(l,'#'+c)));
    const a=F.etats.filter(x=>x!='toujours').map(lib).join(', ')+(F.bouton?'\n'+T('Dernier bouton')+(langue=='fr'?' : ':': ')+nomBouton(F.bouton[1],F.bouton[2]):'');
    for(const d of document.querySelectorAll('.actifs'))if(d.textContent!=a)d.textContent=a;
    const n=new Set(F.etats.filter(x=>x!='bouton')),plus=[...n].filter(x=>!avant.has(x));
    if(avant.size&&plus.length){hist.unshift(new Date().toLocaleTimeString(langue)+'  '+plus.map(lib).join(', '));hist.length=Math.min(hist.length,7);if($('hist'))$('hist').textContent=hist.join('\n')}avant=n;
    if(F.bouton&&F.bouton[0]!=vuB){vuB=F.bouton[0];if(apprBp){apprBp([F.bouton[1],F.bouton[2]]);apprBp=null}if(appr){const l=cfg.touches[appr],b=[F.bouton[1],F.bouton[2]];if(!l.some(x=>x+''==b+''))l.push(b);appr=null;enreg();general()}}
    if(apprAxe&&F.axes)for(const k in F.axes)if(Math.abs(F.axes[k]-(apprAxe.base[k]??F.axes[k]))>.2){const f=apprAxe.f,[c,a]=k.split(':');apprAxe=null;f([c,+a]);break}
    prFlux();if(vue=='Blueprints')bpFlux();jyFlux();surligne();etat()};
  s.onerror=()=>{F={erreur:'Outil arrêté, relance-le'};etat()}}
(async()=>{[C,cfg,ori]=await Promise.all(['/catalogue','/config','/defaut'].map(u=>fetch(u).then(r=>r.json())));
  sauve=JSON.stringify(cfg);
  langue=window.starled?(await window.starled.etat()).langue:choisirLangue(cfg.langue,navigator.languages);
  if(cfg.langue!='auto')langue=cfg.langue;
  if(langue!='fr')T=traducteur(await fetch('/langues/'+langue+'.json').then(r=>r.json()));
  if(langue=='en')VIRG='.';document.documentElement.lang=langue;
  // La page elle-même.
  const w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);while(w.nextNode())if(!w.currentNode.parentElement.closest('svg,script,style'))w.currentNode.data=T(w.currentNode.data);
  for(const e of document.querySelectorAll('[title],[aria-label]'))for(const a of['title','aria-label'])if(e.hasAttribute(a))e.setAttribute(a,T(e.getAttribute(a)));
  for(const[v,i]of[['Effets','v1'],['Test','v3'],['Constructeurs','v4'],['Blueprints','v5']]){V[v]=[stick('Gauche'),stick('Droite')];$(i).append(...V[v].map(x=>x.fig))}
  D=[stick('Gauche',surStick(0)),stick('Droite',surStick(1))];$('v2').append(...D.map(x=>x.fig));
  $('neuve').append(opt('','Nouvelle animation…'),opt('vide','Page vide'),el('optgroup',{label:'À partir de'},...C.anims.filter(a=>a[0]!='rebours').map(a=>opt(...a))));
  $('neuve').onchange=e=>{const v=e.target.value;e.target.value='';creer(v)};
  $('plus').onclick=()=>{const n={nom:T('Nouvel effet'),page,actif:true,quand:'perso1',valeur:'',anim:'flash',cote:'deux',zones:['anneau'],couleurs:['@vif','@base'],vitesse:0,duree:600,priorite:85};cfg.regles.push(n);sel=n;enreg();liste();edit()};
  $('av').onclick=()=>{dec-=parP();liste()};$('ap').onclick=()=>{dec+=parP();liste()};
  if($('quit'))$('quit').onclick=()=>{if(confirm(T('Éteindre l’outil ? Les LED ne réagiront plus au jeu.')))demander('/quitter',{method:'POST'})};
  $('undo').onclick=annuler;$('undo').disabled=true;
  for(const t of['pointerdown','keydown'])addEventListener(t,()=>actif=Date.now(),true);
  addEventListener('keydown',e=>{if(e.ctrlKey&&e.key=='z'&&!/^(text)$/.test(e.target.type||'')){e.preventDefault();annuler()}});
  addEventListener('pagehide',()=>{if(minut)fetch('/config',{method:'PUT',headers:H,body:JSON.stringify(cfg),keepalive:true})});
  addEventListener('pointerdown',e=>{const q=document.querySelector('.pop');if(q&&!q.contains(e.target)&&!e.target.classList.contains('puce'))q.remove();if(!$('bptiroir').contains(e.target)&&!e.target.closest('.pop,#bpouvre'))bpTiroir(false)},true);
  addEventListener('keydown',e=>{if(e.key=='Escape'){document.querySelector('.pop')?.remove();bpTiroir(false)}});
  addEventListener('resize',()=>{if(vue=='Effets')liste();if(vue=='Blueprints')bpCadrer()});
  sel=duPage()[0]||null;an=cfg.animations[0]||null;
  const h=decodeURIComponent(location.hash.slice(1));vue='';bpInit();aller(VUES.includes(h)?h:'Effets');flux();pretOk()})();
