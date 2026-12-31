//! Export du projet vers Covadis et AutoCAD, en Lambert-93 : LandXML 1.2 (axe, courbe projet, surfaces) et DXF (lignes 3D).

use crate::axe::{Element, Point, Repere};
use crate::long::cercle;
use crate::projet::{Etude, Station};
use crate::relief::Relief;
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Format { Landxml, Dxf }

/// Origine du repère local en Lambert-93, et moment de l'export (`AAAA-MM-JJ`, `HH:MM:SS`).
#[derive(Deserialize, Clone, Debug)]
pub struct Export { pub format: Format, pub e0: f64, pub n0: f64, pub date: String, pub heure: String }

/// Demi-largeur de terrain exportée de part et d'autre de l'axe (m), et nombre de points à ne pas dépasser.
const TERRAIN: f64 = 60.0;
const POINTS_TERRAIN: f64 = 40000.0;

pub fn exporter(x: &Export, e: &Etude, relief: &Relief) -> String {
    match x.format { Format::Landxml => landxml(x, e, relief), Format::Dxf => dxf(x, e) }
}

// ---------------------------------------------------------------- surfaces

#[derive(Default)]
struct Surface { points: Vec<[f64; 3]>, faces: Vec<[usize; 3]>, rang: HashMap<[i64; 3], usize> }

impl Surface {
    fn point(&mut self, p: [f64; 3]) -> usize {
        let cle = p.map(|v| (v * 1e4).round() as i64);
        *self.rang.entry(cle).or_insert_with(|| { self.points.push(p); self.points.len() - 1 })
    }

    /// Triangle vu du dessus dans le sens direct ; écarté s'il est plat ou vertical.
    fn face(&mut self, t: [[f64; 3]; 3]) {
        let aire = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
        if aire.abs() < 1e-6 { return; }
        let [a, b, c] = t.map(|p| self.point(p));
        if a != b && b != c && a != c { self.faces.push(if aire > 0.0 { [a, b, c] } else { [a, c, b] }); }
    }
}

/// Bandes tendues entre deux profils : plate-forme (accotement à accotement), ou talus et murs.
fn bandes(stations: &[Station], rangs: &[usize]) -> Surface {
    let mut s = Surface::default();
    for w in stations.windows(2) {
        for &j in rangs {
            let [a, b, c, d] = [w[0].q[j], w[0].q[j + 1], w[1].q[j + 1], w[1].q[j]];
            s.face([a, b, c]);
            s.face([a, c, d]);
        }
    }
    s
}

/// Terrain relevé autour de l'axe, au pas de la grille ou moins serré si le projet est long.
fn terrain(r: &Relief, stations: &[Station]) -> Surface {
    let mut s = Surface::default();
    let axe: Vec<[f64; 2]> = stations.iter().step_by(3).chain(stations.last()).map(|q| [q.q[3][0], q.q[3][1]]).collect();
    let borne = |i: usize, f: fn(f64, f64) -> f64, v: f64| axe.iter().map(|p| p[i]).fold(v, f);
    let (x0, x1) = (borne(0, f64::min, f64::MAX) - TERRAIN, borne(0, f64::max, f64::MIN) + TERRAIN);
    let (y0, y1) = (borne(1, f64::min, f64::MAX) - TERRAIN, borne(1, f64::max, f64::MIN) + TERRAIN);
    let pas = r.pas.map(|p| p * (1..).find(|k| (x1 - x0) * (y1 - y0) / (r.pas[0] * r.pas[1] * (k * k) as f64) < POINTS_TERRAIN).unwrap_or(1) as f64);
    let (nx, ny) = (((x1 - x0) / pas[0]) as usize, ((y1 - y0) / pas[1]) as usize);
    let noeud = |i: usize, j: usize| { let (x, y) = (x0 + i as f64 * pas[0], y0 + j as f64 * pas[1]); r.altitude(x, y).map(|z| [x, y, z]) };
    for j in 0..ny { for i in 0..nx {
        let (x, y) = (x0 + (i as f64 + 0.5) * pas[0], y0 + (j as f64 + 0.5) * pas[1]);
        if axe.iter().all(|p| (p[0] - x).hypot(p[1] - y) > TERRAIN) { continue; }
        if let (Some(a), Some(b), Some(c), Some(d)) = (noeud(i, j), noeud(i + 1, j), noeud(i + 1, j + 1), noeud(i, j + 1)) { s.face([a, b, c]); s.face([a, c, d]); }
    } }
    s
}

// ---------------------------------------------------------------- LandXML

/// Croisement des tangentes aux deux bouts d'une courbe ; `None` si elles sont parallèles.
fn croisement(a: Repere, b: Repere) -> Option<Point> {
    let d = (b.a - a.a).sin();
    if d.abs() < 1e-9 { return None; }
    let t = ((b.x - a.x) * b.a.sin() - (b.y - a.y) * b.a.cos()) / d;
    Some(Point { x: a.x + t * a.a.cos(), y: a.y + t * a.a.sin() })
}

fn landxml(x: &Export, e: &Etude, relief: &Relief) -> String {
    let mut o = String::new();
    // Les coordonnées s'écrivent nord, est, altitude.
    let ne = |p: Point| format!("{:.7} {:.7}", p.y + x.n0, p.x + x.e0);
    let _ = write!(o, concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<LandXML xmlns=\"http://www.landxml.org/schema/LandXML-1.2\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" ",
        "xsi:schemaLocation=\"http://www.landxml.org/schema/LandXML-1.2 http://www.landxml.org/schema/LandXML-1.2/LandXML-1.2.xsd\" version=\"1.2\" date=\"{}\" time=\"{}\" readOnly=\"false\" language=\"French\">\n",
        "<Units><Metric areaUnit=\"squareMeter\" linearUnit=\"meter\" volumeUnit=\"cubicMeter\" temperatureUnit=\"celsius\" pressureUnit=\"milliBars\"/></Units>\n",
        "<CoordinateSystem name=\"RGF93 / Lambert-93\" epsgCode=\"2154\" horizontalDatum=\"RGF93\" verticalDatum=\"NGF-IGN69\"/>\n",
        "<Project name=\"VRD-ISSIMO\"/>\n<Application name=\"VRD-ISSIMO\"/>\n<Alignments>\n<Alignment name=\"Axe 1\" length=\"{:.7}\" staStart=\"0\">\n<CoordGeom>\n"), x.date, x.heure, e.axe.longueur());
    for q in e.axe.elements() { element(&mut o, q, &ne); }
    let _ = write!(o, "</CoordGeom>\n<Profile name=\"Profil en long 1\">\n<ProfSurf name=\"TN\"><PntList2D>");
    for (i, q) in e.stations.iter().enumerate() { let _ = write!(o, "{}{:.4} {:.3}", if i > 0 { " " } else { "" }, q.s, q.tn); }
    o.push_str("</PntList2D></ProfSurf>\n<ProfAlign name=\"Proj 1\">\n");
    for (i, q) in e.long.iter().enumerate() {
        let _ = match cercle(&e.long, i) {
            Some(c) => writeln!(o, "<CircCurve length=\"{:.7}\" radius=\"{}\">{:.7} {:.7}</CircCurve>", c.a - c.de, q.r, q.s, q.z),
            None => writeln!(o, "<PVI>{:.7} {:.7}</PVI>", q.s, q.z),
        };
    }
    o.push_str("</ProfAlign>\n</Profile>\n</Alignment>\n</Alignments>\n<Surfaces>\n");
    for (nom, s) in [("TN", terrain(relief, &e.stations)), ("Projet", bandes(&e.stations, &[1, 2, 3, 4])), ("Talus", bandes(&e.stations, &[0, 5]))] {
        if s.faces.is_empty() { continue; }
        let _ = write!(o, "<Surface name=\"{nom}\"><Definition surfType=\"TIN\"><Pnts>\n");
        for (i, p) in s.points.iter().enumerate() { let _ = writeln!(o, "<P id=\"{}\">{:.4} {:.4} {:.3}</P>", i + 1, p[1] + x.n0, p[0] + x.e0, p[2]); }
        o.push_str("</Pnts><Faces>\n");
        for f in &s.faces { let _ = writeln!(o, "<F>{} {} {}</F>", f[0] + 1, f[1] + 1, f[2] + 1); }
        o.push_str("</Faces></Definition></Surface>\n");
    }
    o.push_str("</Surfaces>\n</LandXML>\n");
    o
}

fn element(o: &mut String, q: &Element, ne: &dyn Fn(Point) -> String) {
    let (a, b) = (q.en(0.0), q.en(q.l));
    let p = |r: Repere| ne(Point { x: r.x, y: r.y });
    let sens = if q.k0 + q.k1 > 0.0 { "ccw" } else { "cw" };
    let pi = croisement(a, b).map_or(String::new(), |p| format!("<PI>{}</PI>", ne(p)));
    let _ = if q.k0 == 0.0 && q.k1 == 0.0 {
        writeln!(o, "<Line length=\"{:.7}\" staStart=\"{:.7}\"><Start>{}</Start><End>{}</End></Line>", q.l, q.s, p(a), p(b))
    } else if q.k0 == q.k1 {
        let r = 1.0 / q.k0;
        let centre = Point { x: a.x - r * a.a.sin(), y: a.y + r * a.a.cos() };
        writeln!(o, "<Curve rot=\"{sens}\" crvType=\"arc\" radius=\"{:.7}\" length=\"{:.7}\" staStart=\"{:.7}\"><Start>{}</Start><Center>{}</Center><End>{}</End></Curve>", r.abs(), q.l, q.s, p(a), ne(centre), p(b))
    } else {
        let rayon = |k: f64| if k == 0.0 { "INF".into() } else { format!("{:.7}", 1.0 / k.abs()) };
        let r = 1.0 / q.k0.abs().max(q.k1.abs());
        writeln!(o, "<Spiral length=\"{:.7}\" radiusStart=\"{}\" radiusEnd=\"{}\" rot=\"{sens}\" spiType=\"clothoid\" constant=\"{:.7}\" staStart=\"{:.7}\"><Start>{}</Start>{pi}<End>{}</End></Spiral>",
            q.l, rayon(q.k0), rayon(q.k1), (r * q.l).sqrt(), q.s, p(a), p(b))
    };
}

// ---------------------------------------------------------------- DXF, format R12 : lu par toutes les versions d'AutoCAD

const CALQUES: [(&str, u8); 13] = [("VRD_AXE", 1), ("VRD_AXE_3D", 1), ("VRD_AXE_TN", 32), ("VRD_RIVE", 7), ("VRD_ACCOTEMENT", 8), ("VRD_TALUS_DEBLAI", 30), ("VRD_TALUS_REMBLAI", 94),
    ("VRD_MUR", 6), ("VRD_PROFILS", 5), ("VRD_NUMEROS", 5), ("VRD_MNT_PROJET", 9), ("VRD_MNT_TALUS", 42), ("0", 7)];

struct Dxf<'a> { o: String, x: &'a Export }

impl Dxf<'_> {
    fn point(&mut self, rang: usize, p: [f64; 3]) {
        let _ = write!(self.o, "1{rang}\n{:.4}\n2{rang}\n{:.4}\n3{rang}\n{:.4}\n", p[0] + self.x.e0, p[1] + self.x.n0, p[2]);
    }

    /// Polyligne 3D (`type` 8), ou plane avec ses arcs : chaque point porte la flèche relative de l'arc qui le suit.
    fn polyligne(&mut self, calque: &str, genre: u8, points: &[([f64; 3], f64)]) {
        if points.len() < 2 { return; }
        let _ = write!(self.o, "0\nPOLYLINE\n8\n{calque}\n66\n1\n70\n{genre}\n10\n0.0\n20\n0.0\n30\n0.0\n");
        for (p, arc) in points {
            let _ = write!(self.o, "0\nVERTEX\n8\n{calque}\n");
            self.point(0, *p);
            if genre == 8 { self.o.push_str("70\n32\n"); } else if *arc != 0.0 { let _ = write!(self.o, "42\n{arc:.12}\n"); }
        }
        let _ = write!(self.o, "0\nSEQEND\n8\n{calque}\n");
    }

    fn ligne3d(&mut self, calque: &str, points: impl Iterator<Item = [f64; 3]>) {
        let p: Vec<_> = points.map(|p| (p, 0.0)).collect();
        self.polyligne(calque, 8, &p);
    }

    fn faces(&mut self, calque: &str, s: &Surface) {
        for f in &s.faces {
            let _ = write!(self.o, "0\n3DFACE\n8\n{calque}\n");
            for (rang, i) in [f[0], f[1], f[2], f[2]].into_iter().enumerate() { self.point(rang, s.points[i]); }
        }
    }
}

fn dxf(x: &Export, e: &Etude) -> String {
    let mut d = Dxf { o: String::new(), x };
    d.o.push_str("0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n1\n0\nLTYPE\n2\nCONTINUOUS\n70\n0\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n0\nENDTAB\n");
    let _ = write!(d.o, "0\nTABLE\n2\nLAYER\n70\n{}\n", CALQUES.len());
    for (nom, couleur) in CALQUES { let _ = write!(d.o, "0\nLAYER\n2\n{nom}\n70\n0\n62\n{couleur}\n6\nCONTINUOUS\n"); }
    d.o.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");

    // Axe en plan : droites et arcs exacts, clothoïdes en segments d'un mètre au plus.
    let mut axe: Vec<([f64; 3], f64)> = Vec::new();
    for q in e.axe.elements() {
        if q.k0 == q.k1 { let a = q.en(0.0); axe.push(([a.x, a.y, 0.0], (q.k0 * q.l / 4.0).tan())); continue; }
        let n = q.l.ceil() as usize;
        axe.extend((0..n).map(|i| { let a = q.en(q.l * i as f64 / n as f64); ([a.x, a.y, 0.0], 0.0) }));
    }
    let fin = e.axe.en(e.axe.longueur());
    axe.push(([fin.x, fin.y, 0.0], 0.0));
    d.polyligne("VRD_AXE", 0, &axe);

    let s = &e.stations;
    d.ligne3d("VRD_AXE_3D", s.iter().map(|q| q.q[3]));
    d.ligne3d("VRD_AXE_TN", s.iter().map(|q| [q.q[3][0], q.q[3][1], q.tn]));
    for (rang, calque) in [(2, "VRD_RIVE"), (4, "VRD_RIVE"), (1, "VRD_ACCOTEMENT"), (5, "VRD_ACCOTEMENT")] { d.ligne3d(calque, s.iter().map(|q| q.q[rang])); }
    // Pieds de talus, une ligne par sens ; un mur a sa tête et son pied.
    for (cote, pied, bord) in [(0, 0, 1), (1, 6, 5)] {
        let nature = |q: &Station| if q.mur[cote] { "VRD_MUR" } else if q.deblai[cote] { "VRD_TALUS_DEBLAI" } else { "VRD_TALUS_REMBLAI" };
        let mut i = 0;
        while i < s.len() {
            let n = nature(&s[i]);
            let j = (i..s.len()).find(|j| nature(&s[*j]) != n).unwrap_or(s.len());
            // La ligne va jusqu'au premier profil de la suivante, sauf entre un mur et un talus.
            let fin = if j < s.len() && n != "VRD_MUR" && !s[j].mur[cote] { j + 1 } else { j };
            d.ligne3d(n, s[i..fin].iter().map(|q| q.q[pied]));
            if n == "VRD_MUR" { d.ligne3d(n, s[i..fin].iter().map(|q| q.q[bord])); }
            i = j;
        }
    }
    for t in &e.tabulation {
        let Some(q) = s.iter().find(|q| (q.s - t.s).abs() < 0.02) else { continue };
        d.ligne3d("VRD_PROFILS", q.q.iter().copied());
        let _ = write!(d.o, "0\nTEXT\n8\nVRD_NUMEROS\n");
        d.point(0, q.q[0]);
        let _ = write!(d.o, "40\n1.0\n1\nP{}\n", t.n);
    }
    d.faces("VRD_MNT_PROJET", &bandes(s, &[1, 2, 3, 4]));
    d.faces("VRD_MNT_TALUS", &bandes(s, &[0, 5]));
    d.o.push_str("0\nENDSEC\n0\nEOF\n");
    d.o
}
