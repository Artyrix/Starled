//! Des robots jouent aux Snake du wiki (docs/the-snake.py) dans le vrai moteur ; chaque image est comparée à un Snake écrit à part.
use starled::{blueprint::Blueprint,config::Config,entrees::Geste,moteur::{Moteur,Suivi},signaux::Signaux,usb::{Cote,Image}};
use std::{collections::VecDeque,time::{Duration,Instant}};
const NOMS:[[&str;7];2]=[["playing","head x","head y","left","food","want row","changed row"],["en jeu","tete x","tete y","gauche","pomme","veut ligne","a change ligne"]];
struct Jeu{m:Moteur,t:Instant,lache:Vec<u16>,k:usize}
impl Jeu{
 fn new(b:&Blueprint,k:usize)->Self{let mut c=Config::defaut();c.regles.clear();c.luminosite=1.0;c.blueprints=vec![b.clone()];c.verifier().expect("blueprint valide");
  let mut j=Jeu{m:Moteur::new(c),t:Instant::now(),lache:vec![],k};j.m.trame(Some(Signaux::default()),j.t);j.avance();j}
 fn avance(&mut self)->[Image;2]{self.t+=Duration::from_millis(17);self.m.suivre(Some(Suivi{id:self.m.cfg.blueprints[0].id.clone(),..Default::default()}),self.t);let i=self.m.images(self.t).0;for b in self.lache.drain(..){self.m.geste(Cote::Droite,Geste::Bouton(b,false),self.t);}i}
 fn appuie(&mut self,n:u16){self.m.geste(Cote::Droite,Geste::Bouton(n,true),self.t);self.lache.push(n)}
 fn v(&self,n:usize)->i64{self.m.observation["vars"][NOMS[self.k][n]].as_f64().unwrap_or(0.0).round() as i64}
}
const CASES:[(u8,i64,i64);14]=[(0x11,0,0),(0x10,1,0),(0x0F,2,0),(0x04,3,0),(0x05,4,0),(0x07,5,0),(0x08,6,0),(0x12,0,1),(0x13,1,1),(0x0D,2,1),(0x0C,3,1),(0x0B,4,1),(0x0A,5,1),(0x09,6,1)];
fn ecran(i:&[Image;2])->Vec<char>{let mut e=vec!['?';29];for(k,im)in i.iter().enumerate(){for(l,x,y)in CASES{let[r,g,b]=im[&l];
 e[(1+x+7*k as i64+14*y)as usize]=if r>200&&g>200&&b>200{'O'}else if g>150&&r<60{'#'}else if g>60&&r<20&&b<40{'q'}else if r>60&&g<40{'*'}else{'.'}}}e}
fn joue(fichier:&str,robot:&str,nb:usize,graine:u64)->usize{
 let w:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(format!("docs/wiki/files/{fichier}")).unwrap()).unwrap();let b:Blueprint=serde_json::from_value(w["blueprint"].clone()).unwrap();
 let langue=fichier.contains("FR") as usize;
 let mut g=graine;let mut alea=move||{g^=g<<13;g^=g>>7;g^=g<<17;g};
 let(mut pas,mut pommes,mut morts,mut victoires,mut record)=(0,0,0,0,0);
 let mut j=Jeu::new(&b,langue);
 for partie in 0..nb{
  for _ in 0..30{j.avance();}
  j.appuie(30);let mut i=j.avance();assert_eq!(j.v(0),1,"démarre");
  let mut corps:VecDeque<i64>=[3,4,5].into();let mut pomme=j.v(4);let mut depuis=j.t;let mut lignes=false;
  loop{
   let e=ecran(&i);let tete=*corps.back().unwrap();
   if j.v(0)==1{for c in 1..=28{let v=if c==tete{'O'}else if c==corps[0]{'q'}else if corps.contains(&c){'#'}else if c==pomme{'*'}else{'.'};
     assert_eq!(e[c as usize],v,"{robot} partie {partie} pas {pas} case {c} {corps:?} pomme {pomme} {}",j.m.observation);}}
   let(x,y,h,v)=((tete-1)%14,(tete-1)/14,j.v(3),j.v(5));let n=|x:i64,y:i64|1+x.rem_euclid(14)+14*y;
   let(ga,ha,dr,ba)=(31,32,33,34);
   match robot{
    "cycle"=>{if y==0&&x==13&&!lignes&&v==0{j.appuie(ba)}else if y==1&&x==13&&h==0{j.appuie(ga)}else if y==1&&x==0&&!lignes&&v==0{j.appuie(ha)}else if y==0&&x==0&&h==1{j.appuie(dr)}}
    "hasard"=>if alea()%25==0{j.appuie(31+(alea()%4)as u16)},
    _=>if v==0&&pomme>0{let(px,py)=((pomme-1)%14,(pomme-1)/14);let droit=n(x+if h==1{-1}else{1},y);
        if(corps.contains(&droit)||(py!=y&&px==x))&&!corps.contains(&n(x,1-y))&&!lignes{j.appuie(if y==0{ba}else{ha})}
        else if lignes{let(p,q)=((px-x).rem_euclid(14),(x-px).rem_euclid(14));if(q<p&&!corps.contains(&n(x-1,y)))||corps.contains(&n(x+1,y)){j.appuie(ga)}else{j.appuie(dr)}}}}
   let av=(j.v(1),j.v(2));
   i=j.avance();
   let(on,ap)=(j.v(0),(j.v(1),j.v(2)));
   if ap!=av{
     pas+=1;depuis=j.t;let l=j.v(6)==1;
     let att=if l{n(x,1-y)}else{n(x+if j.v(3)==1{-1}else{1},y)};
     assert!(!(l&&lignes),"deux changements de ligne de suite");lignes=l;
     assert_eq!(n(ap.0,ap.1),att,"{robot} : au bon endroit");
     if att==pomme{pommes+=1}else{corps.pop_front();}
     if corps.contains(&att){assert_eq!(on,0,"aurait dû perdre");morts+=1;record=record.max(corps.len());break}
     corps.push_back(att);
     let vraie:Vec<i64>=j.m.observation["listes"].as_object().unwrap().values().next().unwrap().as_array().unwrap().iter().map(|x|x.as_f64().unwrap()as i64).collect();
     assert_eq!(vraie,corps.iter().copied().collect::<Vec<_>>());
     if corps.len()==28{for _ in 0..3{j.avance();}assert_eq!(j.v(0),0);victoires+=1;record=28;break}
     assert_eq!(on,1,"perdu sans raison");
   }
   let np=j.v(4);if np>0&&np!=pomme{assert!((1..=28).contains(&np)&&!corps.contains(&np),"pomme sur le serpent");}pomme=np;
   assert!(!j.m.observation["trop"].as_bool().unwrap());assert!(j.t.duration_since(depuis)<Duration::from_secs(3),"figé");
  }
 }
 println!("{robot} : {nb} parties, {pas} pas, {pommes} pommes, {morts} chocs, {victoires} plateaux remplis, plus long serpent {record}");
 victoires
}

#[test]
fn robot_parfait(){assert_eq!(joue("The-Snake.led","cycle",2,7),2)}
#[test]
fn robot_au_hasard(){joue("The-Snake.led","hasard",30,8);}
#[test]
fn robot_gourmand(){joue("The-Snake.led","gourmand",12,9);}
#[test]
fn version_francaise(){joue("The-Snake-FR.led","gourmand",12,5);joue("The-Snake-FR.led","hasard",10,3);}
