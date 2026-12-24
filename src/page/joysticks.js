/* Page Joysticks : état, retour à l'éclairage d'usine, et le joystick unique (bêta). */
const AXN=['X','Y','Z','Rotation X','Rotation Y','Rotation Z','Curseur 1','Curseur 2'],AXV={0:'X',1:'Y',2:'Z',3:'Rotation X',4:'Rotation Y',5:'Rotation Z',6:'Curseur 1',7:'Curseur 2'};
let jyApprend=null,jyRepere=null,jyCle='',jyDit='',jyDit2='';
const envoi=(u,b)=>fetch(u,{method:'PUT',headers:H,body:b}).then(async r=>r.ok?'':await r.text()).catch(()=>'Outil arrêté');
const jyNom=a=>T(a.cle.startsWith('044f:042a')?'SOL-R gauche':a.cle.startsWith('044f:0422')?'SOL-R droit':a.nom.replace(/^Thrustmaster /,''));
async function jyRegle(o){const u=F.unique,e=await envoi('/virtuel',JSON.stringify({actif:u.actif,axes:u.sources,...o}));jyDit2=e;jyCle=''}
function jyAutoriser(){jyDit2='Le système te demande ton accord…';jyCle='';fetch('/autoriser',{method:'POST',headers:H}).then(async r=>{jyDit2=r.ok?'Autorisé.':await r.text();jyCle=''})}
function joysticks(){const G=$('j1'),K=$('j2'),u=F.unique;if(!F.g)return;
  const ligne=(ok,t,d,...b)=>el('div',{className:'t'},el('span',{},el('i',{className:'pt '+ok}),t),el('span',{textContent:d,style:'color:var(--g)'}),...b);
  G.replaceChildren(el('h2',{textContent:'LED des joysticks'}),
    ...[['SOL-R gauche',0],['SOL-R droit',1]].map(([n,i])=>{const e=F.sticks[i],al=F.alim[i],abs=/non branché/.test(e||'');return ligne(F.usine||abs?'':e?'ko':al?'':'ok',n,F.usine?'Éclairage d’usine':abs?'Pas branché':e||al||'Pilotées par Starled',...(/autoriser/.test(e||'')?[el('button',{textContent:'Autoriser',onclick:jyAutoriser})]:[]))}),
    el('h2',{textContent:'Configuration d’usine',style:'margin-top:26px'}),
    el('p',{textContent:F.usine?'Starled ne touche plus aux joysticks. Si des couleurs sont restées, débranche-les puis rebranche-les : elles ne sont pas gardées en mémoire.':'Starled lâche les LED et redémarre les joysticks. Tes effets et tes réglages sont gardés, tu peux reprendre quand tu veux. Fais-le hors d’une partie : le jeu peut les perdre un instant.'}),
    el('div',{className:'l'},el('button',{className:F.usine?'on':'',textContent:F.usine?'Reprendre les LED':'Remettre les joysticks d’usine',onclick:async e=>{
      if(!F.usine&&!confirm(T('Remettre les joysticks dans leur configuration d’usine ? Ils redémarrent un instant.')))return;e.target.disabled=true;const oui=!F.usine;
      jyDit=await envoi('/usine',oui?'oui':'non')||(oui?'C’est fait.':'Starled pilote de nouveau les LED.');jyCle=''}})),
    el('p',{textContent:jyDit,role:'status'}),
    el('p',{style:'margin-top:auto',textContent:'Starled n’écrit que des couleurs. Il ne change ni les axes, ni les boutons, ni le logiciel interne des joysticks.'}));
  if(!u)return K.replaceChildren();
  const A=u.appareils,S=u.sources,choixAxe=(v,f)=>choix(v,[opt('','Aucun'),...A.map(a=>el('optgroup',{label:jyNom(a)},...a.axes.map(x=>opt(a.cle+'|'+x,jyNom(a)+' · '+(AXV[x]||'axe '+x)))))],f);
  K.replaceChildren(el('h2',{},'Joystick unique',el('span',{className:'beta',textContent:'Bêta'})),
    el('p',{textContent:'Le jeu ne voit plus qu’un seul joystick, « Starled Virtual Joystick », toujours le même quel que soit le port USB. Starled y recopie tes gestes, un pour un. À faire une fois : réassigner tes commandes dans le jeu sur ce joystick.'}),
    ...(u.possible?[
      el('div',{className:'l'},el('button',{className:u.actif?'essai':'on',textContent:u.actif?'Arrêter le joystick unique':'Activer le joystick unique',onclick(){jyRegle({actif:!u.actif})}}),
        el('span',{style:'color:var(--g)',role:'status',textContent:jyDit2||(u.erreur?'Problème : '+u.erreur:u.en_marche?'En marche, les vrais joysticks sont mis en sourdine pour le jeu':u.actif?'Démarrage…':'Éteint')}),
        ...(u.interdits.length||/autoriser/.test(u.erreur)?[el('button',{textContent:'Autoriser '+(u.interdits.join(', ')||'le joystick virtuel'),onclick:jyAutoriser})]:[])),
      el('div',{className:'jyl'},...A.map(a=>el('div',{className:'t'},el('span',{},el('i',{className:'pt '+(a.valeurs?'ok':'')}),jyNom(a)),el('span',{style:'color:var(--g)',textContent:(a.boutons?'boutons '+a.premier+' à '+(a.premier+a.boutons-1):'sans bouton')+(a.valeurs?'':', pas branché')})))),
      el('p',{textContent:'Un joystick a 8 axes au plus dans le jeu : choisis ceux qui comptent. « Bouger » attend que tu bouges l’axe voulu.'}),
      el('div',{className:'jya'},...S.map((s,i)=>el('div',{},el('b',{textContent:AXN[i]}),
        choixAxe(s?s.cle+'|'+s.axe:'',v=>{const n=clone(S);if(v){const k=v.lastIndexOf('|');n[i]={cle:v.slice(0,k),axe:+v.slice(k+1),inverse:false}}else n[i]=null;jyRegle({axes:n})}),
        el('button',{textContent:jyApprend==i?'Bouge…':'Bouger',className:jyApprend==i?'on':'',onclick(){jyApprend=jyApprend==i?null:i;jyRepere=clone(A.map(a=>a.valeurs));jyCle='';joysticks()}}),
        el('button',{textContent:'Inverser',disabled:!s,className:s&&s.inverse?'on':'',onclick(){const n=clone(S);n[i].inverse=!n[i].inverse;jyRegle({axes:n})}}),
        el('span',{className:'jauge'},el('i',{id:'jy'+i})))))]
     :[el('p',{textContent:'Pas encore disponible sous Windows : il y faut un pilote de joystick virtuel séparé. Le reste de Starled y fonctionne sans.'})]))}
/* Redessine seulement si l'état change ; les jauges bougent à part. */
function jyFlux(){const u=F.unique;if(vue!='Joysticks')return;
  if(jyApprend!=null&&u)for(const[k,a]of u.appareils.entries())for(const x in a.valeurs||{}){const r=jyRepere?.[k]?.[x];if(r!=null&&Math.abs(a.valeurs[x]-r)>.3){const n=clone(u.sources);n[jyApprend]={cle:a.cle,axe:+x,inverse:false};jyApprend=null;jyRegle({axes:n});break}if(jyApprend==null)break}
  const c=JSON.stringify([F.sticks,F.alim,F.usine,u&&[u.actif,u.en_marche,u.erreur,u.interdits,u.sources,u.appareils.map(a=>[a.cle,!!a.valeurs])],jyApprend,jyDit,jyDit2]);
  if(c!=jyCle&&!$('j2').contains(document.activeElement?.closest('select'))){jyCle=c;joysticks()}
  if(u)u.sortie.forEach((v,i)=>{const b=$('jy'+i);if(b)b.style.width=v*100+'%'})}
const jySuivre=()=>fetch('/virtuel',{method:'POST',headers:H}).catch(()=>{});
