use vrd_issimo::{axe::*, long::*, travers::*};

fn proche(a: f64, b: f64, tol: f64) { assert!((a - b).abs() <= tol, "{a} attendu {b} à {tol} près"); }
fn so(x: f64, y: f64, r: f64, lc: f64) -> Sommet { Sommet { x, y, r, lc } }
fn axe_s() -> Axe {
    Axe::depuis_polygone(&[so(0., 0., 0., 0.), so(500., 0., 240., 67.), so(800., 300., 300., 60.), so(1400., 300., 0., 0.)]).unwrap()
}

#[test]
fn axe_se_ferme_sur_le_dernier_sommet() {
    let a = axe_s();
    let f = a.en(a.longueur());
    proche(f.x, 1400., 1e-6); proche(f.y, 300., 1e-6); proche(f.a, 0., 1e-9);
}

#[test]
fn arc_seul() {
    let a = Axe::depuis_polygone(&[so(0., 0., 0., 0.), so(100., 0., 50., 0.), so(100., 100., 0., 0.)]).unwrap();
    proche(a.longueur(), 100. + std::f64::consts::PI * 25., 1e-9);
}

#[test]
fn clothoide_conforme_a_la_serie() {
    // Fin de la première clothoïde, comparée au développement en série.
    let a = axe_s();
    let (d, c) = (a.elements()[0], a.elements()[1]);
    let f = a.en(c.s + c.l);
    let t: f64 = 67. / 480.;
    proche(f.x - d.l, 67. * (1. - t.powi(2) / 10. + t.powi(4) / 216.), 1e-6);
    proche(f.y, 67. * (t / 3. - t.powi(3) / 42. + t.powi(5) / 1320.), 1e-6);
}

#[test]
fn projection_aller_retour() {
    let a = axe_s();
    for (s, d) in [(10., 3.), (430., -7.), (500., 12.), (610., 0.), (700., -20.), (1000., 5.)] {
        let (s2, d2) = a.projeter(a.vers_plan(s, d));
        proche(s2, s, 1e-6); proche(d2, d, 1e-6);
    }
    proche(a.projeter(Point { x: 50., y: -4. }).1, 4., 1e-9); // déport positif à droite
}

#[test]
fn axes_impossibles_refuses() {
    let court = Axe::depuis_polygone(&[so(0., 0., 0., 0.), so(50., 0., 240., 67.), so(80., 60., 0., 0.)]);
    assert!(matches!(court, Err(ErreurAxe::CoteTropCourt { cote: 1, .. })));
    let long = Axe::depuis_polygone(&[so(0., 0., 0., 0.), so(500., 0., 100., 80.), so(1000., 100., 0., 0.)]);
    assert_eq!(long.unwrap_err(), ErreurAxe::ClothoidesTropLongues { sommet: 2 });
    assert_eq!(Axe::depuis_polygone(&[so(0., 0., 0., 0.)]).unwrap_err(), ErreurAxe::SommetsInsuffisants);
}

#[test]
fn cercle_du_profil_en_long() {
    let v = |s, z, r| SommetLong { s, z, r };
    let pl = [v(0., 100., 0.), v(200., 110., 3000.), v(400., 106., 0.)];
    let c = cercle(&pl, 1).unwrap();
    proche(altitude(&pl, 50.).0, 102.5, 1e-9);
    // Tangent aux deux pentes, sans saut.
    for (s, p) in [(c.de, 0.05), (c.a, -0.02)] {
        proche(altitude(&pl, s + 1e-9).0, altitude(&pl, s - 1e-9).0, 1e-7);
        proche(altitude(&pl, s + 1e-9).1, p, 1e-7); proche(altitude(&pl, s - 1e-9).1, p, 1e-7);
    }
    // Rayon mesuré par trois points de l'arc.
    let [a, b, d] = [150., 200., 250.].map(|s| (s, altitude(&pl, s).0));
    let l = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1);
    let aire = ((b.0 - a.0) * (d.1 - a.1) - (d.0 - a.0) * (b.1 - a.1)).abs() / 2.;
    proche(l(a, b) * l(b, d) * l(d, a) / (4. * aire), 3000., 1e-3);
}

#[test]
fn talus_et_surfaces() {
    let p = |d, z| P { d, z };
    let tn = [p(-20., 5.), p(0., 5.), p(20., 5.)];
    let e = entree_en_terre(&tn, p(4., 3.), Cote::Droite, 1., 2. / 3.).unwrap();
    proche(e.point.d, 6., 1e-9); assert!(e.deblai);
    let e = entree_en_terre(&tn, p(-4., 7.), Cote::Gauche, 1., 2. / 3.).unwrap();
    proche(e.point.d, -7., 1e-9); assert!(!e.deblai);
    assert!(entree_en_terre(&tn, p(4., -30.), Cote::Droite, 1., 1.).is_none());
    let s = surfaces(&[p(0., 0.), p(10., 10.)], &[p(0., 5.), p(10., 5.)]);
    proche(s.deblai, 12.5, 1e-9); proche(s.remblai, 12.5, 1e-9);
}

#[test]
fn metres_imprimes_page_28() {
    // Surfaces imprimées au 0,01 m², d'où les tolérances.
    let c = cubatures(&[(0., Surfaces { deblai: 14.45, remblai: 0. }), (10.768, Surfaces { deblai: 0., remblai: 5.22 })]);
    proche(c[0].application, 5.384, 1e-9); proche(c[0].partiel.deblai, 77.823, 0.05); proche(c[1].partiel.remblai, 28.078, 0.05);
    let l = [(37.337, 74.69), (47.339, 99.82), (57.340, 120.12), (64.634, 120.99), (64.834, 46.9), (67.342, 46.9), (77.344, 0.)];
    let c = cubatures(&l.map(|(s, remblai)| (s, Surfaces { deblai: 0., remblai })));
    proche(c[5].cumul.remblai, 3220.850, 0.1);
}

