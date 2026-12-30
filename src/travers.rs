//! Profils en travers et cubatures. Une ligne est une suite de points triés par déport croissant.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct P { pub d: f64, pub z: f64 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cote { Gauche, Droite }

#[derive(Clone, Copy, Debug)]
pub struct EntreeEnTerre { pub point: P, pub deblai: bool }

#[derive(Clone, Copy, Debug, Default)]
pub struct Surfaces { pub deblai: f64, pub remblai: f64 }

#[derive(Clone, Copy, Debug)]
pub struct Cubature { pub s: f64, pub application: f64, pub partiel: Surfaces, pub cumul: Surfaces }

pub fn z_ligne(l: &[P], d: f64) -> Option<f64> {
    let i = l.partition_point(|p| p.d < d);
    let b = *l.get(i)?;
    if b.d == d { return Some(b.z); }
    let a = l[i.checked_sub(1)?];
    Some(a.z + (b.z - a.z) * (d - a.d) / (b.d - a.d))
}

/// Talus issu du bord de plate-forme. Pentes positives en m/m.
/// `None` : le talus ne rejoint pas le terrain dans la largeur du profil, à signaler.
pub fn entree_en_terre(tn: &[P], bord: P, cote: Cote, deblai: f64, remblai: f64) -> Option<EntreeEnTerre> {
    let zt = z_ligne(tn, bord.d)?;
    let sens = if cote == Cote::Droite { 1.0 } else { -1.0 };
    let en_deblai = zt > bord.z;
    let m = if en_deblai { deblai } else { -remblai };
    let talus = |d: f64| bord.z + m * (d - bord.d) * sens;
    let mut au_dela: Vec<P> = tn.iter().copied().filter(|p| (p.d - bord.d) * sens > 0.0).collect();
    if cote == Cote::Gauche { au_dela.reverse(); }
    let mut a = P { d: bord.d, z: zt };
    for b in au_dela {
        let (e0, e1) = (a.z - talus(a.d), b.z - talus(b.d));
        if e0 * e1 <= 0.0 && e0 != e1 {
            let d = a.d + e0 / (e0 - e1) * (b.d - a.d);
            return Some(EntreeEnTerre { point: P { d, z: talus(d) }, deblai: en_deblai });
        }
        a = b;
    }
    None
}

/// Déblai et remblai entre terrain et projet, sur leur largeur commune.
pub fn surfaces(tn: &[P], projet: &[P]) -> Surfaces {
    let mut s = Surfaces::default();
    let (Some(t0), Some(t1), Some(p0), Some(p1)) = (tn.first(), tn.last(), projet.first(), projet.last())
        else { return s };
    let (a, b) = (t0.d.max(p0.d), t1.d.min(p1.d));
    let mut ds: Vec<f64> = tn.iter().chain(projet).map(|p| p.d).chain([a, b]).filter(|d| (a..=b).contains(d)).collect();
    ds.sort_by(f64::total_cmp);
    ds.dedup();
    let h = |d: f64| Some(z_ligne(tn, d)? - z_ligne(projet, d)?);
    let mut ajouter = |h: f64, l: f64| if h > 0.0 { s.deblai += h * l } else { s.remblai -= h * l };
    for w in ds.windows(2) {
        let (Some(h0), Some(h1)) = (h(w[0]), h(w[1])) else { continue };
        let l = w[1] - w[0];
        if h0 * h1 >= 0.0 {
            ajouter((h0 + h1) / 2.0, l);
        } else {
            let t = h0 / (h0 - h1);
            ajouter(h0 / 2.0, l * t);
            ajouter(h1 / 2.0, l * (1.0 - t));
        }
    }
    s
}

/// Volumes par profils : surface × demi-distance aux profils voisins.
pub fn cubatures(profils: &[(f64, Surfaces)]) -> Vec<Cubature> {
    let mut cumul = Surfaces::default();
    (0..profils.len()).map(|i| {
        let (s, f) = profils[i];
        let avant = if i > 0 { profils[i - 1].0 } else { s };
        let apres = profils.get(i + 1).map_or(s, |p| p.0);
        let application = (apres - avant) / 2.0;
        let partiel = Surfaces { deblai: f.deblai * application, remblai: f.remblai * application };
        cumul.deblai += partiel.deblai;
        cumul.remblai += partiel.remblai;
        Cubature { s, application, partiel, cumul }
    }).collect()
}
