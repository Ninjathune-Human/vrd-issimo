//! Relief : grille d'altitudes de l'IGN et ses courbes de niveau.

use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};

pub type P2 = [f64; 2];

/// Grille régulière d'altitudes en repère local, ligne par ligne du sud au nord. NaN : pas de donnée.
#[derive(Clone, Debug, Default)]
pub struct Relief { pub o: P2, pub pas: P2, pub nx: usize, pub z: Vec<f32> }

impl Relief {
    fn ny(&self) -> usize { self.z.len() / self.nx.max(1) }

    /// Altitude interpolée entre les quatre nœuds voisins.
    pub fn altitude(&self, x: f64, y: f64) -> Option<f64> {
        let (nx, ny) = (self.nx, self.ny());
        let (u, v) = ((x - self.o[0]) / self.pas[0], (y - self.o[1]) / self.pas[1]);
        if nx < 2 || ny < 2 || !(0.0..=(nx - 1) as f64).contains(&u) || !(0.0..=(ny - 1) as f64).contains(&v) { return None; }
        let (i, j) = ((u as usize).min(nx - 2), (v as usize).min(ny - 2));
        let (s, t, k) = (u - i as f64, v - j as f64, j * nx + i);
        let z = |k: usize| self.z[k] as f64;
        let a = (z(k) * (1.0 - s) + z(k + 1) * s) * (1.0 - t) + (z(k + nx) * (1.0 - s) + z(k + nx + 1) * s) * t;
        a.is_finite().then_some(a)
    }

    /// Moyenne pondérée 1-2-1 dans les deux sens, pour des courbes sans tremblé.
    fn adouci(&self) -> Vec<f64> {
        let (nx, ny) = (self.nx, self.ny());
        let passe = |src: &[f64], pas: usize, bord: &dyn Fn(usize) -> (bool, bool)| -> Vec<f64> {
            (0..src.len()).map(|k| {
                let ici = src[k];
                let (debut, fin) = bord(k);
                let voisin = |v: f64| if v.is_nan() { ici } else { v };
                let a = if debut { ici } else { voisin(src[k - pas]) };
                let b = if fin { ici } else { voisin(src[k + pas]) };
                (a + 2.0 * ici + b) / 4.0
            }).collect()
        };
        let z: Vec<f64> = self.z.iter().map(|v| *v as f64).collect();
        let h = passe(&z, 1, &|k| (k % nx == 0, k % nx == nx - 1));
        passe(&h, nx, &|k| (k / nx == 0, k / nx == ny - 1))
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct Courbe {
    pub z: f64,
    /// Courbe maîtresse : trait fort et altitude inscrite.
    pub m: bool,
    /// Fermée.
    pub f: bool,
    pub p: Vec<P2>,
}

#[derive(Serialize, Default)]
pub struct Courbes {
    pub equidistance: f64,
    pub maitresse: f64,
    /// Distance moyenne en plan entre deux courbes (m).
    pub espacement: f64,
    pub courbes: Vec<Courbe>,
}

fn equidistance(denivele: f64) -> (f64, f64) {
    match denivele {
        d if d < 2.5 => (0.25, 1.0),
        d if d < 8.0 => (0.5, 2.0),
        d if d < 250.0 => (1.0, 5.0),
        d if d < 600.0 => (2.0, 10.0),
        _ => (5.0, 25.0),
    }
}

/// Courbes de niveau par carrés mobiles sur les altitudes adoucies.
pub fn courbes(r: &Relief) -> Courbes {
    let (nx, ny, z) = (r.nx, r.ny(), r.adouci());
    let (min, max) = z.iter().filter(|v| v.is_finite()).fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    if min > max { return Courbes::default(); }
    let (eq, maitresse) = equidistance(max - min);
    // Un côté de maille a pour numéro 2 × nœud vers l'est, 2 × nœud + 1 vers le nord.
    let mut niveaux: BTreeMap<i64, HashMap<usize, Vec<usize>>> = BTreeMap::new();
    let mut mailles = 0;
    for k in (0..z.len()).filter(|k| k % nx + 1 < nx && k / nx + 1 < ny) {
        let coins = [z[k], z[k + 1], z[k + nx + 1], z[k + nx]];
        if coins.iter().any(|v| v.is_nan()) { continue; }
        mailles += 1;
        let cotes = [2 * k, 2 * (k + 1) + 1, 2 * (k + nx), 2 * k + 1];
        let (bas, haut) = coins.iter().fold((f64::MAX, f64::MIN), |(m, n), &v| (m.min(v), n.max(v)));
        for n in (bas / eq).floor() as i64 + 1..=(haut / eq).floor() as i64 {
            let h = n as f64 * eq;
            let dessus = coins.map(|v| v >= h);
            let coupes: Vec<usize> = (0..4).filter(|&i| dessus[i] != dessus[(i + 1) % 4]).collect();
            let paires = match coupes[..] {
                [p, q] => vec![(p, q)],
                // Col : le centre de la maille dit quels coins se rejoignent.
                [_, _, _, _] if (coins.iter().sum::<f64>() / 4.0 >= h) == dessus[0] => vec![(0, 1), (2, 3)],
                [_, _, _, _] => vec![(0, 3), (1, 2)],
                _ => vec![],
            };
            let joints = niveaux.entry(n).or_default();
            for (p, q) in paires {
                joints.entry(cotes[p]).or_default().push(cotes[q]);
                joints.entry(cotes[q]).or_default().push(cotes[p]);
            }
        }
    }
    let mut out = Courbes { equidistance: eq, maitresse, ..Default::default() };
    let mut longueur = 0.0;
    for (n, joints) in &niveaux {
        let h = *n as f64 * eq;
        for (suite, f) in chaines(joints) {
            let pts: Vec<P2> = suite.into_iter().map(|cote| {
                let (k, nord) = (cote / 2, cote % 2 == 1);
                let (z0, z1) = (z[k], z[if nord { k + nx } else { k + 1 }]);
                let (t, i, j) = ((h - z0) / (z1 - z0), (k % nx) as f64, (k / nx) as f64);
                let (i, j) = if nord { (i, j + t) } else { (i + t, j) };
                [r.o[0] + i * r.pas[0], r.o[1] + j * r.pas[1]]
            }).collect();
            let l: f64 = pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
            longueur += l;
            // Une bosse de quelques décimètres n'est pas une forme du terrain.
            if l >= 8.0 * r.pas[0] {
                out.courbes.push(Courbe { z: h, m: (h / maitresse).fract() == 0.0, f, p: simplifier(&pts, 0.15) });
            }
        }
    }
    if longueur > 0.0 { out.espacement = mailles as f64 * r.pas[0] * r.pas[1] / longueur; }
    out
}

/// Suites de côtés joints, d'un bout à l'autre ; vrai si la suite se referme.
fn chaines(joints: &HashMap<usize, Vec<usize>>) -> Vec<(Vec<usize>, bool)> {
    let mut departs: Vec<usize> = joints.keys().copied().collect();
    departs.sort_by_key(|c| (joints[c].len(), *c)); // les bouts ouverts d'abord
    let (mut vus, mut out) = (HashSet::new(), Vec::new());
    for depart in departs {
        if !vus.insert(depart) { continue; }
        let (mut suite, mut fin) = (vec![depart], depart);
        while let Some(&s) = joints[&fin].iter().find(|s| !vus.contains(*s)) {
            vus.insert(s);
            suite.push(s);
            fin = s;
        }
        let fermee = suite.len() > 2 && joints[&fin].contains(&depart);
        out.push((suite, fermee));
    }
    out
}

/// Douglas-Peucker, au centimètre.
fn simplifier(p: &[P2], tol: f64) -> Vec<P2> {
    let mut garde = vec![false; p.len()];
    (garde[0], garde[p.len() - 1]) = (true, true);
    let mut pile = vec![(0, p.len() - 1)];
    while let Some((a, b)) = pile.pop() {
        let d = [p[b][0] - p[a][0], p[b][1] - p[a][1]];
        let ecart = |q: P2| {
            let v = [q[0] - p[a][0], q[1] - p[a][1]];
            let t = ((v[0] * d[0] + v[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-12)).clamp(0.0, 1.0);
            (v[0] - d[0] * t).hypot(v[1] - d[1] * t)
        };
        let loin = (a + 1..b).map(|i| (i, ecart(p[i]))).max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, _)) = loin.filter(|l| l.1 > tol) {
            garde[i] = true;
            pile.extend([(a, i), (i, b)]);
        }
    }
    p.iter().zip(garde).filter(|(_, g)| *g).map(|(q, _)| q.map(|v| (v * 100.0).round() / 100.0)).collect()
}
