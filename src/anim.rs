//! Les animations : une couleur et une opacité par LED, à un instant donné.
use crate::usb::Rgb;
use std::f32::consts::TAU;

pub const ANIMS: &[(&str, &str)] = &[
    ("fixe", "Fixe"),
    ("respiration", "Respiration"),
    ("clignote", "Clignotement"),
    ("impulsion", "Impulsions (tir)"),
    ("coeur", "Battement de cœur"),
    ("rotation", "Rotation"),
    ("alterne", "Gyrophare"),
    ("etincelles", "Étincelles"),
    ("flash", "Flash"),
    ("initialisation", "Initialisation des systèmes"),
    ("demarrage", "Montée en puissance"),
    ("extinction", "Extinction progressive"),
    ("balayage", "Balayage"),
    ("explosion", "Explosion"),
    ("jauge", "Jauge"),
    ("degrade", "Dégradé selon la valeur"),
    ("rebours", "Compte à rebours"),
];

/// Anneau dans le sens des aiguilles d'une montre, depuis le haut.
pub const ANNEAU: [u8; 8] = [0x04, 0x05, 0x06, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F];
const CENTRE: (f32, f32) = (170.0, 262.0);

/// Position de chaque LED (repère de SOL-R LED Studio, y vers le bas).
pub fn position(led: u8) -> (f32, f32) {
    if let Some(i) = ANNEAU.iter().position(|l| *l == led) {
        let a = i as f32 / 8.0 * TAU;
        return (CENTRE.0 + 48.0 * a.sin(), CENTRE.1 - 48.0 * a.cos());
    }
    match led {
        0x03 => (161.0, 344.0),
        0x02 => (179.0, 344.0),
        0x01 => (170.0, 359.0),
        0x11 => (52.0, 248.0),
        0x10 => (86.0, 248.0),
        0x12 => (52.0, 275.0),
        0x13 => (86.0, 275.0),
        0x07 => (254.0, 248.0),
        0x08 => (288.0, 248.0),
        0x0A => (254.0, 275.0),
        0x09 => (288.0, 275.0),
        _ => (170.0, 55.0),
    }
}

pub struct Ctx<'a> {
    pub couleurs: &'a [Rgb],
    /// Secondes depuis le déclenchement.
    pub dt: f32,
    /// Avancement de 0 à 1 (animations à durée).
    pub p: f32,
    pub hz: f32,
    pub valeur: f32,
}

type C = [f32; 3];

fn c(ctx: &Ctx, i: usize) -> C {
    ctx.couleurs.get(i).or(ctx.couleurs.last()).map_or([255.0; 3], |c| c.map(f32::from))
}

fn mel(a: C, b: C, k: f32) -> C {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// Couleur le long de la liste, x de 0 (première) à 1 (dernière).
fn liste(ctx: &Ctx, x: f32) -> C {
    let n = ctx.couleurs.len();
    if n < 2 {
        return c(ctx, 0);
    }
    let x = if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 } * (n - 1) as f32;
    let i = (x as usize).min(n - 2);
    mel(c(ctx, i), c(ctx, i + 1), x - i as f32)
}

fn hasard(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    (h ^ (h >> 13)) as f32 / u32::MAX as f32
}

/// `i` sur `n` : rang de la LED dans la zone.
pub fn led(anim: &str, led: u8, i: usize, n: usize, ctx: &Ctx) -> (C, f32) {
    let deux = ctx.couleurs.len() > 1;
    // De la 2e couleur (repos) à la 1re ; avec une seule couleur, on laisse voir dessous.
    let entre = |k: f32| {
        let k = k.clamp(0.0, 1.0);
        if deux { (mel(c(ctx, 1), c(ctx, 0), k), 1.0) } else { (c(ctx, 0), k) }
    };
    let tour = (ctx.hz * ctx.dt).fract();
    let (x, y) = position(led);
    let rang = ANNEAU.iter().position(|l| *l == led).map_or(i as f32 / n as f32, |r| r as f32 / 8.0);
    match anim {
        "respiration" => entre((1.0 - (tour * TAU).cos()) / 2.0),
        "clignote" => entre(if tour < 0.5 { 1.0 } else { 0.0 }),
        "impulsion" => entre((1.0 - tour).powi(2)),
        "coeur" => {
            let b = |t: f32| (-((tour - t) * 14.0).powi(2)).exp();
            entre(b(0.08) + 0.7 * b(0.3))
        }
        "rotation" => entre(1.0 - (tour - rang).rem_euclid(1.0) * 1.8),
        "alterne" => entre(if (x < CENTRE.0 + 0.5) == (tour < 0.5) { 1.0 } else { 0.0 }),
        "etincelles" => {
            let pas = ctx.hz * ctx.dt + hasard(led as u32, 7);
            entre(hasard(led as u32, pas as u32).powi(2) * (1.0 - pas.fract() * 0.6))
        }
        "flash" => (liste(ctx, ctx.p), (1.0 - ctx.p.powi(2)).max(0.0)),
        // Chaque LED grésille à son tour, se stabilise, puis tout valide en deux éclats.
        "initialisation" => {
            let seuil = 0.05 + hasard(led as u32, 3) * 0.55;
            let bruit = hasard(led as u32 + 40, (ctx.dt * 20.0) as u32);
            let k = if ctx.p < seuil {
                if bruit > 0.9 { 0.3 } else { 0.0 }
            } else if ctx.p < seuil + 0.2 {
                if bruit > 0.45 { 1.0 } else { 0.05 }
            } else if ctx.p > 0.84 {
                if ((ctx.p - 0.84) / 0.16 * 2.0).fract() < 0.5 { 0.0 } else { 1.0 }
            } else {
                0.55
            };
            (liste(ctx, ctx.p).map(|v| v * k), ((1.0 - ctx.p) * 25.0).clamp(0.0, 1.0))
        }
        // L'anneau se remplit, les boutons suivent, le pouce s'allume en dernier.
        "demarrage" => {
            let seuil = match led {
                0x00 => 0.8,
                0x01..=0x03 => 0.02,
                _ if ANNEAU.contains(&led) => 0.08 + rang * 0.45,
                _ => 0.55 + (359.0 - y + (x - CENTRE.0).abs()) / 1000.0,
            };
            let d = ctx.p - seuil;
            let k = if d < 0.0 { 0.0 } else { 0.55 + 0.45 * (1.0 - d * 9.0).max(0.0) };
            let eclat = if ctx.p > 0.88 { 1.0 - k } else { 0.0 };
            (liste(ctx, ctx.p).map(|v| v * (k + eclat)), ((1.0 - ctx.p) * 10.0).clamp(0.0, 1.0))
        }
        "extinction" => {
            let seuil = 0.12 + hasard(led as u32, 11) * 0.6;
            let bruit = hasard(led as u32 + 90, (ctx.dt * 18.0) as u32);
            let k = if ctx.p < seuil {
                1.0 - ctx.p * 0.5
            } else if ctx.p < seuil + 0.14 && bruit > 0.5 {
                0.5
            } else {
                0.0
            };
            (liste(ctx, ctx.p).map(|v| v * k), 1.0)
        }
        "balayage" => {
            let front = 370.0 - ctx.p * 420.0; // du bas vers le pouce
            let d = y - front;
            let k = if d < 0.0 { 1.0 + d / 40.0 } else { 1.0 - d / 170.0 };
            (liste(ctx, (d / 170.0).clamp(0.0, 1.0)), k.clamp(0.0, 1.0))
        }
        "explosion" => {
            let r = ((x - CENTRE.0).powi(2) + (y - CENTRE.1).powi(2)).sqrt() / 210.0;
            let t = ctx.p * 1.35 - r * 0.35;
            if t < 0.0 {
                return ([0.0; 3], 0.0);
            }
            let feu = 0.65 + 0.35 * hasard(led as u32, (ctx.dt * 14.0) as u32);
            (liste(ctx, t).map(|v| v * feu), (1.15 - t).clamp(0.0, 1.0))
        }
        "jauge" => {
            let plein = (ctx.valeur * n as f32 - i as f32).clamp(0.0, 1.0);
            (liste(ctx, ctx.valeur).map(|v| v * plein), 1.0)
        }
        "degrade" => (liste(ctx, ctx.valeur), 1.0),
        "rebours" => {
            let v = ctx.valeur.clamp(0.0, 1.0);
            let f = (ctx.dt * (1.0 + 2.0 * v * v)).fract();
            entre(if v >= 1.0 { 1.0 } else { (1.0 - f).powi(2) })
        }
        _ => (c(ctx, 0), 1.0),
    }
}
