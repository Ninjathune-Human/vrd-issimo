//! Profil en long projet, raccordements paraboliques de longueur r × |p2 - p1|.

#[derive(Clone, Copy, Debug)]
pub struct SommetLong { pub s: f64, pub z: f64, pub r: f64 }

/// Altitude et pente à l'abscisse `s`. Au moins deux sommets, abscisses strictement croissantes.
pub fn altitude(pl: &[SommetLong], s: f64) -> (f64, f64) {
    assert!(pl.len() >= 2, "un profil en long demande deux sommets");
    let pente = |i: usize| (pl[i + 1].z - pl[i].z) / (pl[i + 1].s - pl[i].s);
    for i in 1..pl.len() - 1 {
        let (p0, dp) = (pente(i - 1), pente(i) - pente(i - 1));
        let l = pl[i].r * dp.abs();
        let u = s - (pl[i].s - l / 2.0);
        if l > 0.0 && (0.0..=l).contains(&u) {
            return (pl[i].z - p0 * l / 2.0 + p0 * u + dp * u * u / (2.0 * l), p0 + dp * u / l);
        }
    }
    let i = pl.partition_point(|v| v.s <= s).saturating_sub(1).min(pl.len() - 2);
    (pl[i].z + pente(i) * (s - pl[i].s), pente(i))
}
