//! Axe en plan : droites, arcs et clothoïdes sont un même élément à courbure linéaire.

use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point { pub x: f64, pub y: f64 }

/// Point de l'axe avec son cap `a` et sa courbure `k`.
#[derive(Clone, Copy, Debug)]
pub struct Repere { pub x: f64, pub y: f64, pub a: f64, pub k: f64 }

/// Sommet du polygone d'axe. `r` = 0 : pas de raccordement. `lc` : longueur de chaque clothoïde.
#[derive(Clone, Copy, Debug)]
pub struct Sommet { pub x: f64, pub y: f64, pub r: f64, pub lc: f64 }

#[derive(Clone, Copy, Debug)]
pub struct Element { pub s: f64, pub l: f64, pub k0: f64, pub k1: f64, depart: Repere }

#[derive(Clone, Debug)]
pub struct Axe {
    elements: Vec<Element>,
    /// Abscisse de chaque sommet du polygone, prise au milieu de son raccordement.
    milieux: Vec<f64>,
}

/// Les numéros de sommet et de côté partent de 1, comme à l'écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ErreurAxe {
    SommetsInsuffisants,
    ClothoidesTropLongues { sommet: usize },
    CoteTropCourt { cote: usize, manque: f64 },
}

/// Position à la distance `s` du début d'un élément, par intégration de Simpson.
fn parcourir(d: Repere, l: f64, k0: f64, k1: f64, s: f64) -> Repere {
    let cap = |u: f64| d.a + k0 * u + (k1 - k0) * u * u / (2.0 * l);
    let n = 2 * (1.0 + 40.0 * k0.abs().max(k1.abs()) * s).ceil() as usize;
    let h = s / n as f64;
    let (mut x, mut y) = (0.0, 0.0);
    for i in 0..=n {
        let w = if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 };
        let (sin, cos) = cap(i as f64 * h).sin_cos();
        x += w * cos;
        y += w * sin;
    }
    Repere { x: d.x + x * h / 3.0, y: d.y + y * h / 3.0, a: cap(s), k: k0 + (k1 - k0) * s / l }
}

/// Longueur prise sur chaque côté par un raccordement clothoïde, arc, clothoïde tournant de `phi`.
pub fn tangente(r: f64, lc: f64, phi: f64) -> f64 {
    let origine = Repere { x: 0.0, y: 0.0, a: 0.0, k: 0.0 };
    let f = if lc > 0.0 { parcourir(origine, lc, 0.0, 1.0 / r, lc) } else { origine };
    let tau = lc / (2.0 * r);
    (r + f.y - r * (1.0 - tau.cos())) * (phi / 2.0).tan() + f.x - r * tau.sin()
}

impl Element {
    /// Repère à la distance `u` du début de l'élément.
    pub fn en(&self, u: f64) -> Repere { parcourir(self.depart, self.l, self.k0, self.k1, u) }
}

impl Axe {
    /// Raccordement clothoïde, arc, clothoïde symétrique à chaque sommet intermédiaire.
    pub fn depuis_polygone(p: &[Sommet]) -> Result<Axe, ErreurAxe> {
        if p.len() < 2 { return Err(ErreurAxe::SommetsInsuffisants); }
        let cap = |i: usize| (p[i + 1].y - p[i].y).atan2(p[i + 1].x - p[i].x);
        let depart = Repere { x: p[0].x, y: p[0].y, a: cap(0), k: 0.0 };
        let mut axe = Axe { elements: Vec::new(), milieux: vec![0.0] };
        let (mut bout, mut t_prec) = (depart, 0.0);
        for i in 0..p.len() - 1 {
            let (mut t, mut courbe) = (0.0, None);
            if i + 2 < p.len() && p[i + 1].r > 0.0 {
                let Sommet { r, lc, .. } = p[i + 1];
                let phi = (cap(i + 1) - cap(i) + PI).rem_euclid(TAU) - PI;
                let arc = phi.abs() * r - lc;
                if arc < 0.0 { return Err(ErreurAxe::ClothoidesTropLongues { sommet: i + 2 }); }
                t = tangente(r, lc, phi.abs());
                courbe = Some((phi.signum() / r, lc, arc));
            }
            let cote = (p[i + 1].x - p[i].x).hypot(p[i + 1].y - p[i].y);
            let droite = cote - t_prec - t;
            if droite < -1e-6 { return Err(ErreurAxe::CoteTropCourt { cote: i + 1, manque: -droite }); }
            axe.poser(&mut bout, droite, 0.0, 0.0);
            let avant = axe.longueur();
            if let Some((k, lc, arc)) = courbe {
                axe.poser(&mut bout, lc, 0.0, k);
                axe.poser(&mut bout, arc, k, k);
                axe.poser(&mut bout, lc, k, 0.0);
            }
            axe.milieux.push((avant + axe.longueur()) / 2.0);
            t_prec = t;
        }
        if axe.elements.is_empty() { Err(ErreurAxe::SommetsInsuffisants) } else { Ok(axe) }
    }

    fn poser(&mut self, bout: &mut Repere, l: f64, k0: f64, k1: f64) {
        if l < 1e-9 { return; }
        // Deux droites alignées, ou deux morceaux du même arc, ne font qu'un élément.
        if let Some(e) = self.elements.last_mut().filter(|e| e.k0 == e.k1 && k0 == k1 && (e.k0 - k0).abs() < 1e-9) {
            e.l += l;
            *bout = e.en(e.l);
            return;
        }
        let el = Element { s: self.longueur(), l, k0, k1, depart: *bout };
        *bout = el.en(l);
        self.elements.push(el);
    }

    pub fn milieux(&self) -> &[f64] { &self.milieux }

    pub fn elements(&self) -> &[Element] { &self.elements }

    pub fn longueur(&self) -> f64 { self.elements.last().map_or(0.0, |e| e.s + e.l) }

    /// Repère à l'abscisse `s`, bornée aux extrémités de l'axe.
    pub fn en(&self, s: f64) -> Repere {
        let i = self.elements.partition_point(|e| e.s <= s).saturating_sub(1);
        let e = &self.elements[i];
        e.en((s - e.s).clamp(0.0, e.l))
    }

    pub fn vers_plan(&self, s: f64, d: f64) -> Point {
        let q = self.en(s);
        Point { x: q.x + d * q.a.sin(), y: q.y - d * q.a.cos() }
    }

    /// Abscisse et déport du pied le plus proche : amorce tous les 5 m, puis Newton.
    pub fn projeter(&self, p: Point) -> (f64, f64) {
        let lt = self.longueur();
        let n = (lt / 5.0).ceil() as usize;
        let ecart = |s: f64| { let q = self.en(s); (p.x - q.x).hypot(p.y - q.y) };
        let mut s = (0..=n).map(|i| i as f64 * lt / n as f64)
            .min_by(|a, b| ecart(*a).total_cmp(&ecart(*b))).unwrap_or(0.0);
        for _ in 0..20 {
            let q = self.en(s);
            let (sin, cos) = q.a.sin_cos();
            let (dx, dy) = (p.x - q.x, p.y - q.y);
            let ds = (dx * cos + dy * sin) / (1.0 - q.k * (dy * cos - dx * sin)).max(0.1);
            s = (s + ds).clamp(0.0, lt);
            if ds.abs() < 1e-9 { break; }
        }
        let q = self.en(s);
        (s, (p.x - q.x) * q.a.sin() - (p.y - q.y) * q.a.cos())
    }
}
