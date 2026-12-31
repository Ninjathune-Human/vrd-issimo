use vrd_issimo::long::cercle;
use vrd_issimo::projet::{etudier, Couche, Demande, Lacets, Passage, Plan, Reglages, SectionTalus, SommetProjet, Tabulation, Talus, TypeVoie};
use vrd_issimo::relief::{courbes, Relief};

fn relief(f: impl Fn(f64, f64) -> f64) -> Relief {
    let (nx, ny) = (600, 400);
    let z = (0..nx * ny).map(|k| f((k % nx) as f64 - 100.0, (k / nx) as f64 - 200.0) as f32).collect();
    Relief { o: [-100.0, -200.0], pas: [1.0, 1.0], nx, z }
}
fn couche(nom: &str, e: f64, large: bool) -> Couche { Couche { nom: nom.into(), e, large } }
fn reglages() -> Reglages {
    Reglages { voie: TypeVoie::Desserte, chaussee: 6.0, accotement: 1.0, devers: 0.025, talus_deblai: 1.0, talus_remblai: 2.0 / 3.0, couches: vec![couche("BBSG", 0.06, false), couche("GNT", 0.34, true)], decapage: 0.2, reemploi: 1.0, extremites: true, nom_deblai: None, nom_remblai: None, r_min: None, pente_max: None, pente_lacet: None, neige: false, vitesse: 40.0, lacets: Lacets::Partage, ..Default::default() }
}
fn sommet(x: f64, y: f64) -> SommetProjet { SommetProjet { x, y, ..Default::default() } }
fn demande(sommets: Vec<SommetProjet>) -> Demande { Demande { sommets, reglages: reglages(), equidistance: 1.0, maitresse: 5.0, ..Default::default() } }
fn plan(d: &Demande, r: &Relief) -> Plan { etudier(d, r).expect("axe").0 }
/// Versant ondulé.
fn versant(x: f64, y: f64) -> f64 { 100.0 + 0.06 * x + 0.12 * y + 4.0 * (x / 40.0).sin() }

#[test]
fn terres_equilibrees() {
    let p = plan(&demande(vec![sommet(0.0, 0.0), sommet(150.0, 40.0), sommet(320.0, -30.0)]), &relief(versant));
    assert!(p.relief);
    let v = p.volumes;
    assert!(v.deblai > 100.0 && v.remblai > 100.0, "{v:?}");
    assert!(v.solde.abs() <= 0.003 * (v.deblai + v.remblai) + 0.5, "{v:?}");
    // Bouts calés sur le terrain.
    let (a, b) = (&p.stations[0], p.stations.last().unwrap());
    assert!((a.z - a.tn).abs() < 0.01 && (b.z - b.tn).abs() < 0.01);
}

#[test]
fn pente_imposee_tenue_et_terres_equilibrees() {
    let mut s = vec![sommet(0.0, 0.0), sommet(150.0, 40.0), sommet(320.0, -30.0)];
    s[1].p = Some(0.03);
    let mut d = demande(s);
    d.reglages.extremites = false;
    let p = plan(&d, &relief(versant));
    let q: Vec<_> = p.pentes.iter().filter(|q| q.sommet == Some(1)).collect();
    assert_eq!(q.len(), 1);
    assert!((q[0].p - 0.03).abs() < 1e-5 && q[0].impose);
    assert!(p.volumes.solde.abs() <= 0.003 * (p.volumes.deblai + p.volumes.remblai) + 0.5, "{:?}", p.volumes);
}

#[test]
fn altitude_imposee_tenue() {
    let mut s = vec![sommet(0.0, 0.0), sommet(150.0, 40.0), sommet(320.0, -30.0)];
    s[1].z = Some(112.0);
    let p = plan(&demande(s), &relief(versant));
    let n = p.noeuds.iter().find(|n| n.sommet == Some(1)).unwrap();
    assert!((n.z - 112.0).abs() < 1e-3, "{}", n.z);
}

#[test]
fn contraintes_impossibles_signalees() {
    let mut s = vec![sommet(0.0, 0.0), sommet(100.0, 0.0)];
    s[0].z = Some(100.0);
    s[1].z = Some(105.0);
    s[0].p = Some(0.02);
    let p = plan(&demande(s), &relief(|_, _| 100.0));
    assert!(p.alertes.iter().any(|a| a.texte.contains("incompatible")), "{:?}", p.alertes);
}

#[test]
fn volume_sur_terrain_plat() {
    // Tout imposé 1 m au-dessus d'un terrain plat, sans structure ni décapage : remblai calculable à la main.
    let mut s = vec![sommet(0.0, 0.0), sommet(200.0, 0.0)];
    s[0].z = Some(101.0);
    s[1].z = Some(101.0);
    s[0].p = Some(0.0);
    let mut d = demande(s);
    (d.reglages.couches, d.reglages.decapage) = (vec![], 0.0);
    let p = plan(&d, &relief(|_, _| 100.0));
    let (rive, bord) = (1.0 - 0.075, 1.0 - 0.075 - 0.04);
    let surface = 2.0 * ((1.0 + rive) / 2.0 * 3.0 + (rive + bord) / 2.0 + bord * bord * 1.5 / 2.0);
    assert!((p.volumes.remblai - 200.0 * surface).abs() < 0.5, "{} {}", p.volumes.remblai, 200.0 * surface);
    assert!(p.volumes.deblai < 1e-6);
}

#[test]
fn rayon_reduit_faute_de_place() {
    let mut s = vec![sommet(0.0, 0.0), sommet(60.0, 0.0), sommet(60.0, 60.0)];
    s[1].r = Some(200.0);
    let p = plan(&demande(s), &relief(versant));
    assert!(p.raccords[1].reduit && p.raccords[1].r < 61.0 && p.raccords[1].r > 55.0, "{:?}", p.raccords[1]);
}

#[test]
fn pente_automatique_limitee() {
    let p = plan(&demande(vec![sommet(0.0, 0.0), sommet(150.0, 60.0), sommet(300.0, 0.0)]), &relief(|x, _| 100.0 + 6.0 * (x / 25.0).sin()));
    assert!(p.pentes.iter().all(|q| q.p.abs() < 0.125), "{:?}", p.pentes);
}

#[test]
fn devers_a_droite_et_a_gauche() {
    // Virage à gauche : la rive droite, extérieure, est la plus haute.
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(150.0, 0.0), sommet(300.0, 120.0)]);
    d.reglages.voie = TypeVoie::R2;
    d.sommets[1].r = Some(125.0);
    let p = plan(&d, &relief(|_, _| 100.0));
    let m = p.raccords[1].s;
    let q = p.stations.iter().min_by(|a, b| (a.s - m).abs().total_cmp(&(b.s - m).abs())).unwrap();
    // Rive intérieure à 3 + 1,80 m : deux voies de 3,50 + 50 / R.
    assert!((q.q[4][2] - q.z - 0.21).abs() < 0.01 && (q.q[2][2] - q.z + 0.07 * 4.8).abs() < 0.01, "{:?}", q.q);
}

#[test]
fn hors_relief_le_plan_reste() {
    let p = plan(&demande(vec![sommet(0.0, 0.0), sommet(9000.0, 0.0)]), &relief(versant));
    assert!(!p.relief && p.axe.len() > 2 && p.stations.is_empty());
}

#[test]
fn courbes_du_projet_a_leur_altitude() {
    let p = plan(&demande(vec![sommet(0.0, 0.0), sommet(150.0, 40.0), sommet(320.0, -30.0)]), &relief(versant));
    assert!(p.fines.len() + p.fines_talus.len() > 40 && p.fines.len() % 4 == 0);
    let c = courbes(&relief(|x, _| 100.0 + 0.1 * x));
    assert!(c.courbes.iter().all(|c| (c.p[0][0] - (c.z - 100.0) * 10.0).abs() < 0.3));
}

#[test]
fn versant_raide_descendu_a_la_pente_maximale() {
    // 20 % puis plat : la voie descend à 12 % et s'étale, sans jamais dépasser la limite.
    let r = relief(|x, _| 200.0 - 0.2 * x.clamp(0.0, 150.0));
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(300.0, 5.0), sommet(450.0, 0.0)]);
    d.reglages.extremites = true;
    let p = plan(&d, &r);
    assert!(p.pentes.iter().all(|q| q.p.abs() < 0.121), "{:?}", p.pentes);
}

#[test]
fn lacet_au_rayon_minimal_et_elargi() {
    // Deux branches de 120 m qui se referment à 20° : le raccordement simple prendrait 90 m sur chacune.
    let (c, s) = (10f64.to_radians().cos(), 10f64.to_radians().sin());
    let sommets = vec![sommet(120.0 * c, 120.0 * s), sommet(0.0, 0.0), sommet(120.0 * c, -120.0 * s)];
    let p = plan(&demande(sommets), &relief(|x, _| 100.0 + 0.03 * x));
    let q = &p.raccords[1];
    assert!(q.lacet && q.r == p.r_min && p.r_min == 16.0, "{q:?}");
    // La boucle passe par le sommet saisi.
    assert!(p.axe.iter().map(|a| a[0].hypot(a[1])).fold(f64::MAX, f64::min) < 1.0);
    // Aucun rayon sous le minimum, contre-courbes comprises, et un axe sans cassure.
    for w in p.axe.windows(3) {
        let v = |a: [f64; 2], b: [f64; 2]| [b[0] - a[0], b[1] - a[1]];
        let (a, b) = (v(w[0], w[1]), v(w[1], w[2]));
        let l = (a[0].hypot(a[1]) + b[0].hypot(b[1])) / 2.0;
        let k = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]) / l;
        assert!(k.abs() < 1.1 / 16.0, "{k}"); // 10 % : points arrondis au centimètre
    }
    // S = 15 / R, R rayon de la rive intérieure : 13 m.
    let m = p.stations.iter().min_by(|a, b| (a.s - q.s).abs().total_cmp(&(b.s - q.s).abs())).unwrap();
    let large = (m.q[2][0] - m.q[4][0]).hypot(m.q[2][1] - m.q[4][1]);
    assert!((large - 6.0 - 15.0 / 13.0).abs() < 0.03, "{large}");
    // La largeur revient à 6 m loin du virage, sans saut entre deux profils.
    let l: Vec<f64> = p.stations.iter().map(|m| (m.q[2][0] - m.q[4][0]).hypot(m.q[2][1] - m.q[4][1])).collect();
    assert!((l[0] - 6.0).abs() < 0.03 && l.windows(2).all(|w| (w[1] - w[0]).abs() < 1.2), "{l:?}");
}

#[test]
fn rayon_saisi_releve_au_minimum() {
    let mut s = vec![sommet(0.0, 0.0), sommet(150.0, 0.0), sommet(150.0, 150.0)];
    s[1].r = Some(8.0);
    assert_eq!(plan(&demande(s), &relief(versant)).raccords[1].r, 16.0);
}

#[test]
fn le_voisin_cede_avant_le_minimum() {
    // Côté de 40 m entre un grand rayon et un rayon automatique : les deux tiennent au-dessus du minimum.
    let mut s = vec![sommet(0.0, 0.0), sommet(100.0, 0.0), sommet(100.0, 40.0), sommet(200.0, 40.0)];
    s[1].r = Some(300.0);
    let p = plan(&demande(s), &relief(versant));
    assert!(p.raccords[1..3].iter().all(|r| r.r >= 16.0), "{:?}", p.raccords);
}

/// Plus petit rayon de l'axe, mesuré sur ses points.
fn plus_petit_rayon(p: &Plan) -> f64 {
    let v = |a: [f64; 2], b: [f64; 2]| [b[0] - a[0], b[1] - a[1]];
    // Points arrondis au centimètre : ceux qui se touchent presque ne disent rien de la courbe.
    p.axe.windows(3).filter(|w| w.windows(2).all(|c| (c[1][0] - c[0][0]).hypot(c[1][1] - c[0][1]) > 1.0)).map(|w| {
        let (a, b) = (v(w[0], w[1]), v(w[1], w[2]));
        (a[0].hypot(a[1]) + b[0].hypot(b[1])) / 2.0 / (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).abs().max(1e-9)
    }).fold(f64::MAX, f64::min)
}

#[test]
fn tout_trace_passe_au_rayon_minimal() {
    // Zigzags de toutes tailles, bout dessiné avec un, deux ou trois points, puis points au hasard.
    let r = relief(versant);
    let mut traces: Vec<Vec<SommetProjet>> = Vec::new();
    for l in [20.0, 50.0, 90.0] {
        for e in [4.0, 10.0, 18.0, 30.0] {
            for n in [1, 2, 3] {
                let mut s = vec![sommet(100.0 - l / 2.0, 60.0)];
                for k in 0..4 {
                    let (x, sens) = (100.0 + if k % 2 == 0 { l / 2.0 } else { -l / 2.0 }, if k % 2 == 0 { 1.0 } else { -1.0 });
                    for j in 0..n { s.push(sommet(x + if j == 1 && n == 3 { sens * 5.0 } else { 0.0 }, 60.0 - e * (k as f64 + j as f64 / n as f64))); }
                }
                traces.push(s);
            }
        }
    }
    let mut graine = 7u64;
    let mut hasard = || { graine = graine.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (graine >> 33) as f64 / (1u64 << 31) as f64 };
    for k in 0..400 { traces.push((0..3 + k % 6).map(|_| sommet(40.0 + 200.0 * hasard(), -60.0 + 120.0 * hasard())).collect()); }
    for (i, s) in traces.into_iter().enumerate() {
        for voie in [TypeVoie::Montagne, TypeVoie::Desserte] {
            let mut d = demande(s.clone());
            d.reglages.voie = voie;
            let p = etudier(&d, &r).unwrap_or_else(|| panic!("tracé {i} refusé : {s:?}")).0;
            assert!(plus_petit_rayon(&p) > 0.8 * p.r_min, "tracé {i} : {} < {}, {:?}", plus_petit_rayon(&p), p.r_min, p.raccords);
        }
    }
}

#[test]
fn lacet_ferme_par_deux_points() {
    // Deux branches parallèles à 15 m, moins que le diamètre de 32 m : une seule boucle, sans refus.
    let p = plan(&demande(vec![sommet(0.0, 0.0), sommet(120.0, 0.0), sommet(120.0, 15.0), sommet(0.0, 15.0)]), &relief(versant));
    assert!(p.raccords[1].lacet && p.raccords[1].meneur == p.raccords[2].meneur && p.raccords[1].r == 16.0, "{:?}", p.raccords);
    // La boucle va jusqu'au bout tracé, et la voie tourne toujours du même côté : aucune contre-courbe.
    for w in p.axe.windows(3) {
        let v = |a: [f64; 2], b: [f64; 2]| [b[0] - a[0], b[1] - a[1]];
        let (a, b) = (v(w[0], w[1]), v(w[1], w[2]));
        let l = a[0].hypot(a[1]) * b[0].hypot(b[1]);
        assert!((a[0] * b[1] - a[1] * b[0]) / l > -0.02, "contre-courbe en {:?}", w[1]);
    }
    assert!((p.axe.iter().map(|a| a[0]).fold(0.0, f64::max) - 120.0).abs() < 0.2);
}

/// Deux branches de 160 m à 20°, sur un versant de 25 %.
fn epingle(voie: TypeVoie) -> Demande {
    let (c, s) = (10f64.to_radians().cos(), 10f64.to_radians().sin());
    let mut d = demande(vec![sommet(160.0 * c, 160.0 * s), sommet(0.0, 0.0), sommet(160.0 * c, -160.0 * s)]);
    d.reglages.voie = voie;
    d
}

#[test]
fn relief_difficile_valeurs_du_guide() {
    let mut g = reglages();
    g.voie = TypeVoie::Montagne;
    // Chaussée de 8 m, 6,50 m à l'intérieur : 11,50 m à l'axe, arrondis à 12.
    assert_eq!((g.norme().r_min, g.norme().pente), (12.0, 0.10));
    g.neige = true;
    g.lacets = Lacets::Autocar;
    assert_eq!((g.norme().r_min, g.norme().pente), (22.0, 0.08));
    (g.r_min, g.pente_max) = (Some(9.0), Some(0.14));
    assert_eq!((g.norme().r_min, g.norme().pente), (9.0, 0.14));
}

#[test]
fn lacet_de_montagne() {
    let p = plan(&epingle(TypeVoie::Montagne), &relief(|_, y| 100.0 + 0.25 * y));
    let q = &p.raccords[1];
    assert!(q.lacet && q.r == 12.0 && (q.sl - 2.0).abs() < 1e-9 && q.lc == 0.0, "{q:?}");
    // Dans la boucle, 10 % au plus au bord interne : 10 x 7 / 12 = 5,8 % à l'axe.
    assert!(p.pentes.iter().filter(|t| (t.s1 - q.s).abs() < 1.0 || (t.s0 - q.s).abs() < 1.0).all(|t| t.p.abs() < 0.0593), "{:?}", p.pentes);
}

#[test]
fn branches_voisines_sans_recouvrement() {
    // Aucun point d'un talus n'est plus près d'une autre branche que de la sienne.
    let p = plan(&epingle(TypeVoie::Montagne), &relief(|_, y| 100.0 + 0.25 * y));
    for m in &p.stations {
        for pied in [m.q[0], m.q[6]] {
            let d = (pied[0] - m.q[3][0]).hypot(pied[1] - m.q[3][1]);
            let proche = p.stations.iter().map(|o| (pied[0] - o.q[3][0]).hypot(pied[1] - o.q[3][1])).fold(f64::MAX, f64::min);
            assert!(proche > d - 0.05, "{} : {proche} < {d}", m.s);
        }
    }
}

#[test]
fn pente_resultante_limitee() {
    let mut d = epingle(TypeVoie::Montagne);
    d.reglages.extremites = false;
    d.sommets[0].p = Some(-0.09);
    let p = plan(&d, &relief(|_, y| 100.0 + 0.25 * y));
    let m = p.stations.iter().min_by(|a, b| (a.s - p.raccords[1].s + 8.0).abs().total_cmp(&(b.s - p.raccords[1].s + 8.0).abs())).unwrap();
    let devers = (m.q[4][2] - m.z).abs() / (m.q[4][0] - m.q[3][0]).hypot(m.q[4][1] - m.q[3][1]);
    assert!(devers < 0.0445, "{devers}");
}

fn droite() -> Demande { demande(vec![sommet(0.0, 0.0), sommet(205.0, 0.0)]) }

#[test]
fn tabulation_numerotee() {
    let mut d = droite();
    d.passages = vec![Passage { x: 47.3, y: 2.0, ..Default::default() }, Passage { x: 100.2, y: 0.0, ..Default::default() }];
    d.tabulation = Tabulation { pas: 50.0, mini: 5.0, plan: false, milieux: false, long: false, extremes: false, premier: 1 };
    let p = plan(&d, &relief(versant));
    let l: Vec<_> = p.tabulation.iter().map(|t| (t.n, (t.s * 10.0).round() / 10.0, t.passage)).collect();
    // Les intermédiaires repartent de chaque point de passage, sans finir à moins de 5 m du suivant.
    assert_eq!(l, vec![(1, 0.0, None), (2, 47.3, Some(0)), (3, 97.3, None), (4, 100.2, Some(1)), (5, 150.2, None), (6, 205.0, None)].into_iter().filter(|q| q.0 != 3).enumerate().map(|(i, q)| (i as u32 + 1, q.1, q.2)).collect::<Vec<_>>());
    // Un vrai profil de calcul à chacun, et des cumuls qui finissent aux volumes du projet.
    assert!(p.tabulation.iter().all(|t| p.stations.iter().any(|s| (s.s - t.s).abs() < 1e-6 && s.z == t.z)));
    let f = p.tabulation.last().unwrap();
    assert!((f.cumul_deblai - p.volumes.deblai).abs() < 1e-6 && (f.cumul_remblai - p.volumes.remblai).abs() < 1e-6);
}

#[test]
fn pente_bloquee_entre_deux_points_de_passage() {
    let mut d = droite();
    d.passages = vec![Passage { x: 60.0, y: 0.0, p: Some(0.05), ..Default::default() }, Passage { x: 130.0, y: 0.0, ..Default::default() }];
    let p = plan(&d, &relief(versant));
    let q: Vec<_> = p.pentes.iter().filter(|q| q.impose).collect();
    assert!(q.len() == 1 && (q[0].p - 0.05).abs() < 1e-5 && (q[0].s0 - 60.0).abs() < 1e-6 && (q[0].s1 - 130.0).abs() < 1e-6, "{q:?}");
    assert!(p.volumes.solde.abs() <= 0.003 * (p.volumes.deblai + p.volumes.remblai) + 0.5);
    // Altitude imposée au point de passage.
    d.passages[1].z = Some(110.0);
    let p = plan(&d, &relief(versant));
    assert!((p.noeuds.iter().find(|n| n.passage == Some(1)).unwrap().z - 110.0).abs() < 1e-3);
}

#[test]
fn mur_a_un_pour_mille_sur_une_section() {
    // Voie 3 m au-dessus d'un terrain plat ; terre armée à droite entre 50 et 150 m.
    let mut d = droite();
    d.sommets[0].z = Some(103.0);
    d.sommets[0].p = Some(0.0);
    d.reglages.extremites = false;
    let talus = Talus { p: 2.0 / 3.0, nom: None };
    d.sections = vec![SectionTalus { de: [50.0, 0.0], a: [150.0, 0.0], gauche: false, droite: true, deblai: Some(talus), remblai: Some(Talus { p: 1000.0, nom: Some("Terre armée".into()) }) }];
    let p = plan(&d, &relief(|_, _| 100.0));
    let m = &p.murs;
    let h = 3.0 - 0.075 - 0.04;
    assert!(m.len() == 1 && m[0].droite && m[0].nom == "Terre armée", "{m:?}");
    assert!((m[0].s0 - 50.0).abs() < 0.06 && (m[0].s1 - 150.0).abs() < 0.06 && (m[0].hauteur - h).abs() < 0.01 && (m[0].surface - 100.0 * h).abs() < 0.5, "{m:?}");
    // Le pied reste décalé de h / 1000 : jamais deux points à la même place en plan.
    let s = p.stations.iter().find(|s| (s.s - 100.0).abs() < 1e-6).unwrap();
    let fruit = (s.q[6][0] - s.q[5][0]).hypot(s.q[6][1] - s.q[5][1]);
    assert!((fruit - h / 1000.0).abs() < 2e-4, "{fruit}");
    // Hors de la section et de l'autre côté, le talus courant.
    assert!(!s.mur[0] && p.stations.iter().filter(|s| s.s < 49.9 || s.s > 150.1).all(|s| !s.mur[1] && (s.q[6][1] - s.q[5][1]).abs() > 4.0));
}

#[test]
fn rayons_en_long_de_la_vitesse() {
    let n = |voie, vitesse| { let n = Reglages { voie, vitesse, ..reglages() }.norme(); (n.saillant, n.rentrant) };
    // ARP 2022, tableau 12.
    assert_eq!(n(TypeVoie::R2, 70.0), (1300.0, 1300.0));
    assert_eq!(n(TypeVoie::R1, 90.0), (3100.0, 2100.0));
    assert_eq!(n(TypeVoie::Montagne, 40.0), (220.0, 250.0));
    let s = Reglages { saillant: Some(500.0), ..reglages() }.norme();
    assert_eq!((s.saillant, s.rentrant), (500.0, 250.0));
}

#[test]
fn cercles_au_rayon_de_la_norme() {
    // Terrain très cassé, sommets rapprochés : les pentes s'adaptent, les rayons tiennent.
    let r = relief(|x, y| 100.0 + 0.1 * y + 6.0 * (x / 15.0).sin() + if x > 160.0 { -8.0 } else { 0.0 });
    for (voie, v) in [(TypeVoie::Desserte, 30.0), (TypeVoie::Montagne, 40.0), (TypeVoie::Montagne, 60.0)] {
        let mut d = demande([0.0, 90.0, 125.0, 200.0, 300.0].iter().enumerate().map(|(i, x)| sommet(*x, 15.0 * (i % 2) as f64)).collect());
        (d.reglages.voie, d.reglages.vitesse) = (voie, v);
        let p = plan(&d, &r);
        for (i, q) in p.noeuds.iter().enumerate().skip(1).take(p.noeuds.len() - 2) {
            let dp = p.pentes[i].p - p.pentes[i - 1].p;
            assert!(dp.abs() < 1e-5 || q.r > 0.999 * q.min, "{v} {q:?} {dp}");
            assert!(q.a <= p.noeuds[i + 1].de + 1e-6, "{q:?}");
        }
        assert!(p.pentes.iter().all(|q| !q.forte), "{:?}", p.pentes);
        assert!(!p.alertes.iter().any(|a| a.texte.contains("saillant") || a.texte.contains("rentrant")), "{:?}", p.alertes);
    }
}

#[test]
fn altitude_imposee_sur_la_route_et_rayon_saisi() {
    let mut s = vec![sommet(0.0, 0.0), sommet(150.0, 0.0), sommet(300.0, 0.0)];
    (s[1].z, s[1].rv) = (Some(108.0), Some(400.0));
    let p = plan(&demande(s), &relief(|_, _| 100.0));
    let n = p.noeuds.iter().find(|n| n.sommet == Some(1)).unwrap();
    assert!((n.z - 108.0).abs() < 1e-3 && (n.r - 400.0).abs() < 1e-6 && n.zs > 108.1, "{n:?}");
    let q = p.stations.iter().min_by(|a, b| (a.s - 150.0).abs().total_cmp(&(b.s - 150.0).abs())).unwrap();
    assert!((q.z - 108.0).abs() < 0.02, "{q:?}");
}

#[test]
fn pentes_tenues_malgre_une_section_bloquee() {
    // Rampe bloquée à 4 % avant une longue descente : ni les pentes ni les rayons ne doivent céder tant qu'une solution existe.
    let r = relief(|x, _| if x < 180.0 { 168.0 + 0.055 * x } else { 178.0 - 0.09 * (x - 180.0) });
    for p0 in [0.0, 0.02, 0.04, 0.06] {
        let mut d = demande(vec![sommet(0.0, 0.0), sommet(136.0, 0.0), sommet(188.0, 0.0), sommet(205.0, 0.0), sommet(400.0, 0.0)]);
        (d.reglages.voie, d.reglages.vitesse) = (TypeVoie::Montagne, 40.0);
        d.sommets[1].p = Some(p0);
        let p = plan(&d, &r);
        assert!(p.pentes.iter().all(|q| q.p.abs() < 0.1005), "{p0} {:?}", p.pentes);
        assert!(p.noeuds.iter().all(|q| q.r < 1e-9 || q.r > 0.99 * q.min), "{p0} {:?}", p.noeuds);
    }
}

/// Règle de Covadis : deux droites ou deux courbes ne se suivent jamais, en plan comme en long, et tout est tangent.
#[test]
fn droites_et_courbes_alternees() {
    let mut graine = 7u64;
    let mut hasard = move || { graine = graine.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (graine >> 33) as f64 / (1u64 << 31) as f64 };
    let r = relief(versant);
    let (mut lus, mut courts) = (0, 0);
    for essai in 0..200 {
        let n = 3 + (hasard() * 5.0) as usize;
        let mut d = demande((0..n).map(|_| sommet(20.0 + 340.0 * hasard(), -110.0 + 220.0 * hasard())).collect());
        (d.reglages.voie, d.reglages.vitesse) = if essai % 4 == 0 { (TypeVoie::R2, 70.0) } else { (TypeVoie::Montagne, 30.0 + 10.0 * (essai % 3) as f64) };
        if essai % 5 == 0 { d.sommets[1].z = Some(120.0); }
        if essai % 7 == 0 { d.sommets[0].p = Some(0.03); }
        let (p, Some(e)) = etudier(&d, &r).expect("axe") else { continue };
        lus += 1;
        // Plan : droite, courbe (clothoïde, arc, clothoïde), droite...
        let q = e.axe.elements();
        assert!(q[0].k0 == 0.0 && q[0].k1 == 0.0 && q[q.len() - 1].k1 == 0.0, "{essai}");
        for w in q.windows(2) {
            let droite = |i: usize| w[i].k0 == 0.0 && w[i].k1 == 0.0;
            let arc = |i: usize| w[i].k0 == w[i].k1 && w[i].k0 != 0.0;
            assert!(!(droite(0) && droite(1)) && !(arc(0) && arc(1)), "{essai} {w:?}");
            assert!((w[0].k1 - w[1].k0).abs() < 1e-9 || droite(0) || droite(1), "{essai} {w:?}");
            let (a, b) = (e.axe.en(w[1].s - 1e-6), e.axe.en(w[1].s + 1e-6));
            assert!((a.x - b.x).hypot(a.y - b.y) < 1e-4 && ((a.a - b.a).sin()).abs() < 1e-5, "{essai} {a:?} {b:?}");
        }
        assert!(q.iter().filter(|x| x.k0 == 0.0 && x.k1 == 0.0).all(|x| x.l > 1.0), "{essai} {:?}", q.iter().map(|x| (x.k0, x.l)).collect::<Vec<_>>());
        // Long : pente, cercle, pente...
        let l = &e.long;
        for i in 1..l.len() - 1 {
            let c = cercle(l, i).expect("un cercle à chaque rupture");
            let avant = if i > 1 { cercle(l, i - 1).unwrap().a } else { 0.0 };
            assert!(c.de - avant > 0.0 && c.a > c.de, "{essai} {i} {l:?}");
            if c.de - avant < 1.0 { courts += 1; }
        }
        assert!(p.pentes.windows(2).all(|w| (w[0].p - w[1].p).abs() > 4e-3 || w[0].impose || w[1].impose || p.reperes.iter().any(|q| (q.s - w[0].s1).abs() < 1e-6)), "{essai} {:?}", p.pentes);
    }
    assert!(lus > 120 && courts < 8, "{lus} projets lus, {courts} pentes de moins de 1 m");
}

#[test]
fn export_pour_covadis() {
    use vrd_issimo::export::{exporter, Export};
    let r = relief(versant);
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(150.0, 0.0), sommet(150.0, 90.0), sommet(10.0, 90.0)]);
    d.reglages.voie = TypeVoie::Montagne;
    d.sections = vec![SectionTalus { de: [40.0, 0.0], a: [100.0, 0.0], gauche: true, droite: false, deblai: Some(Talus { p: 1000.0, nom: Some("Berlinoise".into()) }), remblai: Some(Talus { p: 1000.0, nom: Some("Terre armée".into()) }) }];
    let (p, e) = etudier(&d, &r).unwrap();
    let e = e.unwrap();
    let f = exporter(&Export { e0: 1_032_500.0, n0: 6_298_800.0, date: "2026-12-31".into(), heure: "10:00:00".into() }, &e, &r);
    assert_eq!(f.len(), 5);
    for (nom, t) in &f { assert!(!t.contains("NaN") && !t.contains("inf"), "{nom}"); }
    // LandXML : nord puis est ; un élément par droite et par arc, un cercle par rupture de pente, trois surfaces.
    let x = &f[0].1;
    assert!(x.contains("<Start>6298800.0000000 1032500.0000000</Start>"));
    let n = |t: &str| x.matches(t).count();
    assert_eq!(n("<Line ") + n("<Curve ") + n("<Spiral "), e.axe.elements().len());
    assert_eq!((n("<PVI>"), n("<CircCurve "), n("<Surface ")), (2, e.long.len() - 2, 3));
    for (_, t) in &f[1..4] {
        assert!(t.starts_with("0\nSECTION\n") && t.ends_with("0\nEOF\n"));
        assert_eq!(t.matches("0\nPOLYLINE\n").count(), t.matches("0\nSEQEND\n").count());
    }
    // Deux demi-profils : le courant, et les murs de la section, à gauche seulement.
    assert_eq!(f[3].1.matches("0\nPOLYLINE\n").count(), 12);
    let fiche = &f[4].1;
    assert!(fiche.contains("déblai 100000,00 % (Berlinoise, fruit 1/1000)"), "{fiche}");
    let lignes: Vec<_> = fiche.lines().filter(|l| l.starts_with('P') && l.contains("VRD_COURANT")).collect();
    assert_eq!(lignes.len(), p.tabulation.len());
    assert_eq!(lignes.iter().filter(|l| l.contains("VRD_SECTION_1")).count(), p.tabulation.iter().filter(|t| t.s > 39.9 && t.s < 100.1).count());
}

#[test]
fn peignes_aux_points_caracteristiques() {
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(150.0, 0.0), sommet(260.0, 90.0)]);
    (d.reglages.voie, d.reglages.vitesse) = (TypeVoie::R2, 70.0);
    d.tabulation.milieux = true;
    let (p, e) = etudier(&d, &relief(versant)).unwrap();
    let e = e.unwrap();
    let pose = |s: f64, nature: &str| assert!(p.tabulation.iter().any(|t| (t.s - s).abs() < 0.1 && t.nature.to_lowercase().contains(&nature.to_lowercase())), "{nature} à {s} : {:?}", p.tabulation.iter().map(|t| (t.s, &t.nature)).collect::<Vec<_>>());
    let q = e.axe.elements();
    assert_eq!(q.len(), 5);
    for (i, n) in ["Début de clothoïde", "Début d'arc", "Fin d'arc", "Fin de clothoïde"].iter().enumerate() { pose(q[i + 1].s, n); }
    pose(q[2].s + q[2].l / 2.0, "Milieu d'arc");
    for i in 1..e.long.len() - 1 { let c = cercle(&e.long, i).unwrap(); pose(c.de, "Début de raccordement"); pose(c.a, "Fin de raccordement"); }
    // Entre deux points caractéristiques, des profils tous les 20 m, le dernier à 5 m au moins du suivant.
    for w in p.tabulation.windows(2) {
        let l = w[1].s - w[0].s;
        assert!(l < 25.0 && (!w[1].nature.is_empty() || (l - 20.0).abs() < 1e-9) && (w[0].nature.is_empty() || w[1].nature.is_empty()) || !w[0].nature.is_empty() && !w[1].nature.is_empty(), "{w:?}");
    }
    // Droites et courbes de l'axe, bout à bout.
    assert_eq!(p.troncons.iter().map(|t| t.courbe).collect::<Vec<_>>(), [false, true, true, true, false]);
    assert!(p.troncons.windows(2).all(|w| w[0].a == w[1].de) && p.troncons[4].a == p.axe.len() - 1);
    // Les peignes s'ajoutent après l'équilibre des terres, sans le rompre.
    let v = plan(&d, &relief(|x, y| 100.0 + 0.02 * x + 0.01 * y + 2.0 * (x / 30.0).sin())).volumes;
    assert!(v.solde.abs() < 0.01 * (v.deblai + v.remblai) + 1.0, "{v:?}");
}

/// Chemin étroit : 4 m de chaussée, lacet de 6 m de rayon, surlargeur de 3 m, et fond de forme jusqu'au bord des accotements.
#[test]
fn chemin_etroit() {
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(80.0, 0.0), sommet(80.0, 14.0), sommet(0.0, 16.0)]);
    d.reglages = Reglages { voie: TypeVoie::Chemin, chaussee: 4.0, accotement: 0.5, vitesse: 20.0, devers: 0.0, ..d.reglages };
    let (p, e) = etudier(&d, &relief(|x, y| 100.0 + 0.02 * x + 0.05 * y)).unwrap();
    let e = e.unwrap();
    assert_eq!(p.r_min, 6.0);
    let r = &p.raccords[1];
    assert!(r.r >= 6.0 && r.r < 9.0 && r.sl == 3.0, "{r:?}");
    let t = e.travers(20.0);
    let large = |l: &[[f64; 2]], z: f64| l.iter().filter(|q| (q[1] - z).abs() < 0.021).map(|q| q[0]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
    let (a, b) = large(&t.arase, t.z - 0.4);
    assert!((b - a - 5.0).abs() < 0.01, "{a} {b}");
}

/// Deux sommets au fond d'un lacet : un seul arc tangent aux trois côtés, pas deux courbes séparées par un bout de droite.
#[test]
fn deux_sommets_un_seul_arc() {
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(80.0, 0.0), sommet(84.0, 17.0), sommet(0.0, 30.0)]);
    d.reglages = Reglages { voie: TypeVoie::Chemin, chaussee: 4.0, accotement: 0.5, vitesse: 20.0, ..d.reglages };
    let p = plan(&d, &relief(|x, y| 100.0 + 0.02 * x + 0.05 * y));
    assert_eq!(p.troncons.iter().map(|t| t.courbe).collect::<Vec<_>>(), [false, true, false]);
    assert!(p.raccords[1].r > 8.0 && (p.raccords[1].r - p.raccords[2].r).abs() < 1e-9, "{:?}", p.raccords);
}

/// Couches superposées : volumes d'une ligne droite calculables à la main, et couches et accotements remplissent toute la structure.
#[test]
fn couches_de_chaussee() {
    let mut d = demande(vec![sommet(0.0, 0.0), sommet(200.0, 0.0)]);
    d.reglages.couches = vec![couche("BBSG", 0.06, false), couche("GB3", 0.10, false), couche("GNT", 0.30, true)];
    let (p, e) = etudier(&d, &relief(|x, _| 100.0 + 0.02 * x)).unwrap();
    let v: Vec<_> = p.couches.iter().map(|m| (m.nom.as_str(), m.volume)).collect();
    // Chaussée de 6 m, accotements de 1 m, sur 200 m.
    for (q, (nom, juste)) in v.iter().zip([("BBSG", 72.0), ("GB3", 120.0), ("GNT", 480.0), ("Accotements", 64.0)]) { assert!(q.0 == nom && (q.1 - juste).abs() < 0.01, "{v:?}"); }
    assert_eq!(v.len(), 4);
    let t = e.unwrap().travers(100.0);
    let aire = |c: &[[f64; 2]]| (0..c.len()).map(|i| { let (a, b) = (c[i], c[(i + 1) % c.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>().abs() / 2.0;
    assert!((t.couches.iter().map(|c| aire(&c.contour)).sum::<f64>() - 8.0 * 0.46).abs() < 0.01);
}

/// Montée suivie d'une descente, avec un virage de 60 m juste après la crête.
fn crete_avant_virage(coordonner: bool) -> Plan {
    let mut s = vec![sommet(0.0, 0.0), sommet(170.0, 0.0), sommet(300.0, 110.0)];
    s[1].r = Some(60.0);
    let mut d = demande(s);
    d.reglages = Reglages { voie: TypeVoie::Montagne, chaussee: 5.5, vitesse: 40.0, coordonner: Some(coordonner), ..d.reglages };
    plan(&d, &relief(|x, _| 110.0 - 0.07 * (x - 130.0).abs()))
}

#[test]
fn profil_en_long_accorde_aux_virages() {
    let signale = |p: &Plan, m: &str| p.alertes.iter().any(|a| a.texte.contains(m));
    let sans = crete_avant_virage(false);
    assert!(signale(&sans, "Point haut qui cache"), "{:?}", sans.alertes);
    let avec = crete_avant_virage(true);
    assert!(!signale(&avec, "Point haut qui cache") && !signale(&avec, "Rayon en long"), "{:?}", avec.alertes);
    // Dans le virage, au moins 6 fois son rayon.
    let r = &avec.raccords[1];
    for n in avec.noeuds.iter().filter(|n| n.r > 0.0 && (n.s - r.s).abs() < 5.0) { assert!(n.r >= 0.99 * 6.0 * r.r, "{n:?}"); }
}

#[test]
fn perte_de_trace_signalee() {
    // Ligne droite : bosse, creux, bosse. À 40 km/h, la route ne doit pas réapparaître à moins de 180 m.
    let droite = |z: [f64; 3]| {
        let mut d = demande(vec![sommet(0.0, 0.0), sommet(240.0, 0.0)]);
        d.passages = [60.0, 120.0, 180.0].iter().zip(z).map(|(x, z)| Passage { x: *x, y: 0.0, z: Some(z), ..Default::default() }).collect();
        plan(&d, &relief(|_, _| 100.0)).alertes.iter().any(|a| a.texte.contains("Perte de tracé"))
    };
    assert!(droite([104.0, 98.0, 104.0]));
    assert!(!droite([101.0, 101.5, 101.0]));
}

#[test]
fn section_du_seul_deblai() {
    // Voie horizontale : remblai avant 100 m, déblai après. Une section de déblai posée partout ne touche pas au remblai.
    let mut d = droite();
    (d.sommets[0].z, d.sommets[0].p) = (Some(103.0), Some(0.0));
    d.reglages.extremites = false;
    let r = relief(|x, _| 100.0 + 0.03 * x);
    let avant = plan(&d, &r);
    d.sections = vec![SectionTalus { de: [0.0, 0.0], a: [200.0, 0.0], gauche: true, droite: false, deblai: Some(Talus { p: 5.0, nom: None }), remblai: None }];
    let p = plan(&d, &r);
    let pied = |p: &Plan, s: f64, cote: usize| { let q = p.stations.iter().min_by(|a, b| (a.s - s).abs().total_cmp(&(b.s - s).abs())).unwrap(); let [i, j] = [[0, 1], [6, 5]][cote]; (q.deblai[cote], (q.q[i][1] - q.q[j][1]).abs(), q.section[cote]) };
    let (a, b) = (pied(&avant, 20.0, 0), pied(&p, 20.0, 0));
    assert!(!b.0 && b.2.is_none() && (a.1 - b.1).abs() < 0.02, "{a:?} {b:?}");
    let (a, b) = (pied(&avant, 180.0, 0), pied(&p, 180.0, 0));
    assert!(b.0 && b.2 == Some(0) && b.1 < a.1 / 3.0, "{a:?} {b:?}");
    let (a, b) = (pied(&avant, 180.0, 1), pied(&p, 180.0, 1));
    assert!(b.2.is_none() && (a.1 - b.1).abs() < 0.02, "{a:?} {b:?}");
}
