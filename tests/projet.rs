use vrd_issimo::projet::{etudier, Demande, Plan, Reglages, SommetProjet, TypeVoie};
use vrd_issimo::relief::{courbes, Relief};

fn relief(f: impl Fn(f64, f64) -> f64) -> Relief {
    let (nx, ny) = (600, 400);
    let z = (0..nx * ny).map(|k| f((k % nx) as f64 - 100.0, (k / nx) as f64 - 200.0) as f32).collect();
    Relief { o: [-100.0, -200.0], pas: [1.0, 1.0], nx, z }
}
fn reglages() -> Reglages {
    Reglages { voie: TypeVoie::Desserte, chaussee: 6.0, accotement: 1.0, devers: 0.025, talus_deblai: 1.0, talus_remblai: 2.0 / 3.0, structure: 0.4, decapage: 0.2, reemploi: 1.0, extremites: true }
}
fn sommet(x: f64, y: f64) -> SommetProjet { SommetProjet { x, y, ..Default::default() } }
fn demande(sommets: Vec<SommetProjet>) -> Demande { Demande { sommets, reglages: reglages(), equidistance: 1.0, maitresse: 5.0 } }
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
    let q: Vec<_> = p.pentes.iter().filter(|q| q.cote == 1).collect();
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
    (d.reglages.structure, d.reglages.decapage) = (0.0, 0.0);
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
    assert!((q.q[4][2] - q.z - 0.21).abs() < 0.01 && (q.q[2][2] - q.z + 0.21).abs() < 0.01, "{:?}", q.q);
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
