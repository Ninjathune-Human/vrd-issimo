//! Profil en long projet : des pentes raccordées par des arcs de cercle.

/// Croisement de deux pentes, et rayon du cercle qui les raccorde.
#[derive(Clone, Copy, Debug)]
pub struct SommetLong { pub s: f64, pub z: f64, pub r: f64 }

/// Cercle tangent aux deux pentes : abscisses de tangence, centre, et sens (1 : rentrant, -1 : saillant).
#[derive(Clone, Copy, Debug)]
pub struct Cercle { pub de: f64, pub a: f64, s: f64, z: f64, r: f64, sens: f64 }

impl Cercle {
    /// Point haut (vrai) ou bas du profil, s'il tombe sur ce cercle.
    pub fn extremum(&self) -> Option<(f64, bool)> { (self.s > self.de && self.s < self.a).then_some((self.s, self.sens < 0.0)) }
}

pub fn cercle(pl: &[SommetLong], i: usize) -> Option<Cercle> {
    if i == 0 || i + 1 >= pl.len() || pl[i].r <= 0.0 { return None; }
    let v = pl[i];
    let angle = |a: SommetLong, b: SommetLong| (b.z - a.z).atan2(b.s - a.s);
    let (a0, a1) = (angle(pl[i - 1], v), angle(v, pl[i + 1]));
    let (sens, t) = ((a1 - a0).signum(), v.r * ((a1 - a0).abs() / 2.0).tan());
    let de = v.s - t * a0.cos();
    (t > 1e-6).then(|| Cercle { de, a: v.s + t * a1.cos(), s: de - sens * v.r * a0.sin(), z: v.z - t * a0.sin() + sens * v.r * a0.cos(), r: v.r, sens })
}

/// Altitude et pente à l'abscisse `s`. Au moins deux sommets, abscisses strictement croissantes.
pub fn altitude(pl: &[SommetLong], s: f64) -> (f64, f64) {
    assert!(pl.len() >= 2, "un profil en long demande deux sommets");
    let i = pl.partition_point(|v| v.s <= s).saturating_sub(1).min(pl.len() - 2);
    for c in [cercle(pl, i), cercle(pl, i + 1)].into_iter().flatten().filter(|c| s >= c.de && s <= c.a) {
        let d = s - c.s;
        let h = (c.r * c.r - d * d).sqrt();
        return (c.z - c.sens * h, c.sens * d / h);
    }
    let p = (pl[i + 1].z - pl[i].z) / (pl[i + 1].s - pl[i].s);
    (pl[i].z + p * (s - pl[i].s), p)
}
