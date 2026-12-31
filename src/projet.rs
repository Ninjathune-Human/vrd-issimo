//! Projet complet : axe, ligne rouge équilibrée, profils en travers, volumes, courbes de niveau modifiées.

use crate::axe::{Element, tangente, Axe, Point, Sommet};
use crate::long::{altitude, cercle, SommetLong};
use crate::relief::{Relief, P2};
use crate::travers::{entree_en_terre, surfaces, Cote, Surfaces, P};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// À partir de cette pente, un talus est un mur.
const PENTE_MUR: f64 = 100.0;
/// Demi-largeur du terrain lu de part et d'autre de l'axe (m).
const PORTEE: i32 = 80;

// ---------------------------------------------------------------- entrée

#[derive(Deserialize, Clone, Debug, Default)]
pub struct SommetProjet {
    pub x: f64,
    pub y: f64,
    /// Rayon et clothoïde demandés ; absents : choisis selon le type de voie.
    pub r: Option<f64>,
    pub lc: Option<f64>,
    /// Surlargeur de chaussée en courbe, côté intérieur ; absente : selon le type de voie.
    pub sl: Option<f64>,
    /// Altitude imposée.
    pub z: Option<f64>,
    /// Pente imposée de l'alignement qui part de ce sommet (m/m).
    pub p: Option<f64>,
    /// Rayon du raccordement en long ; absent : selon la vitesse.
    pub rv: Option<f64>,
}

#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TypeVoie { Chemin, Desserte, #[default] Montagne, R2, R1 }

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Reglages {
    pub voie: TypeVoie,
    pub chaussee: f64,
    pub accotement: f64,
    /// Pente transversale en alignement (m/m).
    pub devers: f64,
    /// Pentes des talus, hauteur sur base.
    pub talus_deblai: f64,
    pub talus_remblai: f64,
    /// Nom de l'ouvrage quand le talus courant est un mur.
    #[serde(default)]
    pub nom_deblai: Option<String>,
    #[serde(default)]
    pub nom_remblai: Option<String>,
    /// Couches de chaussée, de la surface au fond de forme.
    #[serde(default)]
    pub couches: Vec<Couche>,
    /// Épaisseur de terre végétale décapée (m).
    pub decapage: f64,
    /// Part des déblais réutilisable en remblai.
    pub reemploi: f64,
    /// Extrémités calées sur le terrain.
    pub extremites: bool,
    /// Rayon à l'axe et pente à ne pas dépasser ; absents : selon le type de voie.
    #[serde(default)]
    pub r_min: Option<f64>,
    #[serde(default)]
    pub pente_max: Option<f64>,
    /// Pente à l'axe dans un lacet ; absente : la pente maximale est tenue au bord intérieur.
    #[serde(default)]
    pub pente_lacet: Option<f64>,
    /// Vitesse de circulation (km/h) : elle donne la distance d'arrêt, donc les rayons en long.
    #[serde(default = "vitesse_usuelle")]
    pub vitesse: f64,
    /// Rayons en long, saillant et rentrant ; absents : selon la vitesse.
    #[serde(default)]
    pub saillant: Option<f64>,
    #[serde(default)]
    pub rentrant: Option<f64>,
    /// Relief difficile seulement : route sujette à la neige ou au verglas, croisement en lacet.
    #[serde(default)]
    pub neige: bool,
    #[serde(default)]
    pub lacets: Lacets,
    /// Profil en long calé sur les virages ; absent : selon le type de voie.
    #[serde(default)]
    pub coordonner: Option<bool>,
}

fn vitesse_usuelle() -> f64 { 40.0 }

/// Couche de chaussée : matériau, épaisseur (m), et `large` si elle passe aussi sous les accotements.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Couche { pub nom: String, pub e: f64, #[serde(default)] pub large: bool }

/// Ce qui remplit l'accotement à côté des couches limitées à la chaussée.
pub const ACCOTEMENTS: &str = "Accotements";

/// Façon dont un poids lourd passe un lacet, et rayon de la rive intérieure qui en découle (ARP 2022, p. 91).
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Lacets {
    /// Il prend toute la chaussée, portée à 8 m : 6,50 m.
    #[default]
    Partage,
    /// Il reste dans sa voie : 11 m pour un semi-remorque, 13,50 m pour un autocar.
    Semi,
    Autocar,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Demande {
    pub sommets: Vec<SommetProjet>,
    pub reglages: Reglages,
    pub equidistance: f64,
    pub maitresse: f64,
    #[serde(default)]
    pub passages: Vec<Passage>,
    #[serde(default)]
    pub sections: Vec<SectionTalus>,
    #[serde(default)]
    pub tabulation: Tabulation,
}

/// Point de passage : un profil au droit de ce point, et une rupture possible de la ligne rouge.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Passage {
    pub x: f64,
    pub y: f64,
    /// Altitude imposée, et pente imposée de la section qui en part (m/m).
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub rv: Option<f64>,
}

/// Talus : hauteur sur base, et nom de l'ouvrage s'il s'agit d'un mur (hauteur 1000 pour base 1, jamais vertical).
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Talus { pub p: f64, pub nom: Option<String> }

/// Talus propres à une section d'axe, entre deux points et d'un côté ou des deux. Une section peut ne régler que le déblai,
/// ou que le remblai. La dernière l'emporte.
#[derive(Deserialize, Clone, Debug)]
pub struct SectionTalus { pub de: P2, pub a: P2, pub gauche: bool, pub droite: bool, pub deblai: Option<Talus>, pub remblai: Option<Talus> }
impl SectionTalus {
    /// Talus de déblai (0) ou de remblai (1).
    pub fn talus(&self, n: usize) -> Option<&Talus> { [&self.deblai, &self.remblai][n].as_ref() }
}

/// Réglage des peignes : points caractéristiques du plan, puis du profil en long, puis profils intermédiaires.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(default)]
pub struct Tabulation {
    /// Débuts et fins des droites, des arcs et des clothoïdes ; milieux des arcs.
    pub plan: bool,
    pub milieux: bool,
    /// Débuts et fins des cercles du profil en long ; ses points hauts et bas.
    pub long: bool,
    pub extremes: bool,
    /// Un profil tous les `pas` mètres dans chaque intervalle restant, 0 : aucun, et à `mini` mètres au moins du point qui le ferme.
    pub pas: f64,
    pub mini: f64,
    /// Numéro du premier profil.
    pub premier: u32,
}

impl Default for Tabulation {
    fn default() -> Self { Tabulation { plan: true, milieux: false, long: true, extremes: true, pas: 20.0, mini: 5.0, premier: 1 } }
}

/// Valeurs de projet d'un type de voie.
pub struct Norme {
    pub r_min: f64,
    pub r_conseil: f64,
    /// Au-delà de ce rayon, pas de dévers vers l'intérieur. 0 : jamais.
    pub rdn: f64,
    pub pente: f64,
    pub saillant: f64,
    pub rentrant: f64,
    /// Distance d'arrêt (m).
    pub arret: f64,
    /// Longueur parcourue en une seconde (m) : droite à garder entre deux courbes, en plan comme en long, et développement
    /// au-dessous duquel une courbe de faible angle prend un plus grand rayon.
    pub seconde: f64,
    /// Longueur des pentes choisies par le calcul.
    pub pas_long: f64,
    /// Profil en long calé sur les virages.
    pub coordonne: bool,
    /// Distance sous laquelle la route ne doit pas réapparaître après avoir disparu (m).
    pub perte: f64,
}

impl Reglages {
    /// Épaisseur de toute la structure (m).
    pub fn epaisseur(&self) -> f64 { self.couches.iter().map(|q| q.e).sum() }

    /// R1, R2 : ARP 2022, tableaux 10 à 12. Montagne (relief difficile) : ARP 2022, chapitre 6. Desserte : valeurs usuelles ; 11 m à l'intérieur, comme une voie engins
    /// (arrêté du 25 juin 1980). Les rayons intérieurs s'entendent surlargeur comprise.
    pub fn norme(&self) -> Norme {
        let n = |r_min: f64, r_conseil: f64, rdn, pente, pas_long| {
            let (arret, saillant, rentrant) = self.rayons_en_long();
            let r_min = self.r_min.unwrap_or(r_min).max(self.chaussee / 2.0 + 2.0);
            Norme { r_min, r_conseil: r_conseil.max(r_min), rdn, pente: self.pente_max.unwrap_or(pente), saillant, rentrant, arret, seconde: self.vitesse / 3.6, pas_long,
                coordonne: self.coordonner.unwrap_or(!matches!(self.voie, TypeVoie::Chemin | TypeVoie::Desserte)),
                // Sétra 2006 : 180 m à 40 km/h, 500 m à 90 km/h ; entre les deux, une droite.
                perte: (180.0 + 6.4 * (self.vitesse - 40.0)).max(100.0) }
        };
        let axe = |interieur: f64| (interieur + self.chaussee / 2.0 + self.surlargeur_interieure(interieur)).ceil();
        match self.voie {
            // Une voie étroite, pour véhicules légers et petits camions : 4 m de chaussée, 7 m dans les lacets.
            TypeVoie::Chemin => n(6.0, 15.0, 0.0, 0.16, 40.0),
            TypeVoie::Desserte => n(axe(11.0), 30.0, 0.0, 0.12, 60.0),
            TypeVoie::Montagne => {
                let interieur = match self.lacets { Lacets::Partage => 6.5, Lacets::Semi => 11.0, Lacets::Autocar => 13.5 };
                n(axe(interieur), 30.0, 400.0, if self.neige { 0.08 } else { 0.10 }, 60.0)
            }
            TypeVoie::R2 => n(125.0, 200.0, 400.0, 0.07, 150.0),
            TypeVoie::R1 => n(240.0, 400.0, 400.0, 0.06, 250.0),
        }
    }

    /// Distance d'arrêt, rayon saillant et rayon rentrant pour la vitesse de circulation.
    /// Arrêt : guide de visibilité du Cerema (2018), en courbe et en palier. Saillant : l'oeil à 1,10 m voit à cette distance un
    /// obstacle de 0,50 m. Rentrant : 0,3 m/s² d'accélération verticale, 0,5 toléré en relief difficile et en desserte.
    /// À 70 et 90 km/h, ce sont les minimums de l'ARP 2022, tableau 12 : 1 300 et 1 300 m, 3 100 et 2 100 m.
    fn rayons_en_long(&self) -> (f64, f64, f64) {
        let v = self.vitesse / 3.6;
        let frein = if self.vitesse <= 50.0 { 0.46 } else if self.vitesse <= 70.0 { 0.44 } else { 0.41 };
        let arret = 1.8 * v + 1.2 * v * v / (2.0 * 9.81 * frein);
        let confort = if matches!(self.voie, TypeVoie::Montagne | TypeVoie::Desserte | TypeVoie::Chemin) { 0.5 } else { 0.3 };
        let rond = |r: f64| { let pas = if r > 1000.0 { 100.0 } else { 10.0 }; (r / pas).ceil() * pas };
        let saillant = rond(arret * arret / (2.0 * (1.1f64.sqrt() + 0.5f64.sqrt()).powi(2)));
        (arret, self.saillant.unwrap_or(saillant), self.rentrant.unwrap_or(rond(v * v / confort)))
    }

    /// Surlargeur pour un rayon de rive intérieure. Desserte : S = 15 / R sous 50 m (voie engins). Relief difficile : voies de
    /// 3,50 + 25 / R, puis 3,50 + 30 / R sous 50 m, sans dépasser 8 m de chaussée si les poids lourds la prennent toute.
    fn surlargeur_interieure(&self, ri: f64) -> f64 {
        if self.voie == TypeVoie::Desserte { return if ri < 50.0 { 15.0 / ri } else { 0.0 }; }
        let large = 2.0 * (3.5 + if ri < 50.0 { 30.0 } else { 25.0 } / ri);
        if self.lacets == Lacets::Partage && large > 8.0 { return (8.0 - self.chaussee).max(0.0); }
        // Une chaussée de 5,50 m compte comme deux voies de 3 m.
        (large - self.chaussee.max(6.0)).max(0.0)
    }

    /// Surlargeur totale de la chaussée pour un rayon à l'axe. Au-delà du relief difficile et de la desserte : ARP 2022, tableau 6.
    pub fn surlargeur(&self, r: f64) -> f64 {
        let ri = (r - self.chaussee / 2.0).max(1.0);
        match self.voie {
            TypeVoie::Chemin => return if r < 100.0 { (30.0 / r).min(3.0) } else { 0.0 },
            TypeVoie::Desserte => return self.surlargeur_interieure(ri),
            TypeVoie::Montagne if ri < 200.0 => return self.surlargeur_interieure(ri),
            _ => {}
        }
        let voie = if r < 200.0 { 3.5 + 50.0 / r } else if r < 300.0 { 3.5 } else if r < 350.0 { 3.25 } else { 0.0 };
        (2.0 * voie - self.chaussee.max(6.0)).max(0.0)
    }

    /// Dévers vers l'intérieur d'une courbe de rayon `r`, `None` si le profil en toit suffit.
    fn devers_courbe(&self, r: f64) -> Option<f64> {
        let (rdn, plein) = match self.voie { TypeVoie::Chemin | TypeVoie::Desserte => return None, TypeVoie::Montagne | TypeVoie::R2 => (400.0, 125.0), TypeVoie::R1 => (400.0, 240.0) };
        (r < rdn).then(|| (0.025 + 0.045 * (1.0 / r.max(plein) - 1.0 / rdn) / (1.0 / plein - 1.0 / rdn)).min(0.07))
    }

    /// Longueur de gauchissement : 2 l |Δd|, à deux voies.
    fn gauchissement(&self, r: f64) -> f64 { self.chaussee * 100.0 * (self.devers_courbe(r).unwrap_or(0.025) + 0.025) }

    /// Clothoïde : max(gauchissement ; 6 R^0,4) sous 1,5 Rdn. Supprimable en relief difficile : absente, sauf saisie.
    fn clothoide(&self, r: f64) -> f64 {
        if self.voie == TypeVoie::Montagne || r >= 1.5 * self.norme().rdn { return 0.0; }
        self.gauchissement(r).max(6.0 * r.powf(0.4))
    }

    /// Sans clothoïde, longueur d'alignement où se prennent dévers et surlargeur. Relief difficile : la moitié du gauchissement, 20 m au moins.
    fn transition(&self, r: f64) -> f64 {
        if self.voie == TypeVoie::Montagne { (self.gauchissement(r) / 2.0).max(20.0) } else { self.clothoide(r).max(15.0) }
    }
}

// ---------------------------------------------------------------- sortie

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Raccord {
    pub s: f64,
    pub r: f64,
    pub lc: f64,
    /// Surlargeur, côté intérieur.
    pub sl: f64,
    /// Boucle d'un virage très fermé, et son centre.
    pub lacet: bool,
    pub centre: Option<P2>,
    /// Demi-longueur de la boucle.
    #[serde(skip)]
    demi: f64,
    /// Lacet dont les branches se chevauchent.
    pub serre: bool,
    /// Rayon demandé, réduit faute de place.
    pub reduit: bool,
    /// Sommet qui représente le virage, quand plusieurs n'en forment qu'un.
    pub meneur: usize,
}

#[derive(Serialize, Clone, Debug)]
/// Tronçon de la ligne rouge. Sa section part d'un sommet ou d'un point de passage, qui porte la pente imposée.
pub struct Pente { pub sommet: Option<usize>, pub passage: Option<usize>, pub s0: f64, pub s1: f64, pub p: f64, pub impose: bool, pub forte: bool, #[serde(skip)] max: f64 }

#[derive(Serialize, Clone, Debug)]
pub struct Noeud { pub s: f64, /// Altitude de la route, puis du croisement des deux pentes.
    pub z: f64, pub zs: f64, /// Cercle de raccordement : rayon, minimum à respecter, et points de tangence.
    pub r: f64, pub min: f64, pub de: f64, pub a: f64, /// Sommet du polygone d'axe, sinon point intermédiaire.
    pub sommet: Option<usize>, pub passage: Option<usize> }

/// Sommet ou point de passage, à l'altitude de la route. `dernier` : sommet du virage qui porte la pente de la suite.
#[derive(Serialize, Clone, Debug)]
pub struct Repere { pub s: f64, pub z: f64, pub sommet: Option<usize>, pub dernier: Option<usize>, pub passage: Option<usize> }

/// Profil tabulé.
#[derive(Serialize, Clone, Debug)]
pub struct Tabule {
    pub n: u32,
    pub s: f64,
    /// Rang du point de passage, s'il y en a un.
    pub passage: Option<usize>,
    /// Points caractéristiques à cet endroit ; vide pour un profil intermédiaire.
    pub nature: String,
    pub tn: f64,
    pub z: f64,
    pub pente: f64,
    /// Surfaces du profil (m²) et volumes cumulés depuis l'origine (m³).
    pub deblai: f64,
    pub remblai: f64,
    pub cumul_deblai: f64,
    pub cumul_remblai: f64,
    /// Hauteur du talus ou du mur, à gauche et à droite.
    pub hauteurs: [f64; 2],
}

/// Mur, d'un seul tenant.
#[derive(Serialize, Clone, Debug)]
pub struct Mur { pub nom: String, pub droite: bool, pub s0: f64, pub s1: f64, /// Hauteur maximale, et surface vue de face.
    pub hauteur: f64, pub surface: f64, #[serde(skip)] derniere: f64, #[serde(skip)] rang: usize }

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Alerte { pub s: f64, pub texte: String }

#[derive(Serialize, Clone, Copy, Debug, Default)]
pub struct Volumes { pub deblai: f64, pub remblai: f64, pub decapage: f64, /// Déblais réutilisables moins remblais.
    pub solde: f64 }

/// Quantité d'une couche : volume (m³) et surface vue de dessus (m²). `rang` : sa place dans les réglages, absente pour les accotements.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Metre { pub nom: String, pub rang: Option<usize>, pub volume: f64, pub surface: f64 }

#[derive(Serialize, Clone, Debug)]
pub struct Station {
    pub s: f64,
    pub tn: f64,
    pub z: f64,
    /// Pied gauche, accotement, rive, axe, rive, accotement, pied droit.
    pub q: [[f64; 3]; 7],
    /// Talus en déblai, à gauche et à droite.
    pub deblai: [bool; 2],
    /// Talus arrêté avant le terrain.
    pub ouvert: [bool; 2],
    /// Mur plutôt que talus.
    pub mur: [bool; 2],
    /// Section de talus appliquée, à gauche et à droite.
    pub section: [Option<usize>; 2],
    /// Sections de déblai et de remblai, de chaque côté.
    #[serde(skip)]
    pub sections: [[Option<usize>; 2]; 2],
}

/// Élément de l'axe en plan, du point `de` au point `a` ; une clothoïde est une courbe.
#[derive(Serialize, Clone, Copy, Debug)]
pub struct Troncon { pub courbe: bool, pub de: usize, pub a: usize, /// Abscisses de ses bouts, et sens de la courbe : 1 à gauche, -1 à droite.
    pub s0: f64, pub s1: f64, pub sens: f64 }

#[derive(Serialize, Default, Debug)]
pub struct Plan {
    pub longueur: f64,
    /// Rayon minimal du type de voie.
    pub r_min: f64,
    pub pente_max: f64,
    /// Distance d'arrêt et rayons en long, selon la vitesse.
    pub arret: f64,
    pub saillant: f64,
    pub rentrant: f64,
    pub coordonne: bool,
    /// Pente limite à l'axe du premier lacet.
    pub pente_lacet: Option<f64>,
    pub axe: Vec<P2>,
    /// Droites et courbes de l'axe : rangs de leurs points dans `axe`.
    pub troncons: Vec<Troncon>,
    pub raccords: Vec<Raccord>,
    /// Faux si l'axe sort du relief chargé : le plan seul est rendu.
    pub relief: bool,
    pub stations: Vec<Station>,
    /// Ruptures de la ligne rouge, puis sommets et points de passage, qu'elles s'y trouvent ou non.
    pub noeuds: Vec<Noeud>,
    pub reperes: Vec<Repere>,
    pub pentes: Vec<Pente>,
    pub volumes: Volumes,
    pub couches: Vec<Metre>,
    /// Courbes de niveau du projet, en segments x1, y1, x2, y2.
    pub fines: Vec<f64>,
    pub maitresses: Vec<f64>,
    /// Courbes fines des talus, à part : trop serrées pour être toujours montrées.
    pub fines_talus: Vec<f64>,
    pub alertes: Vec<Alerte>,
    pub tabulation: Vec<Tabule>,
    pub murs: Vec<Mur>,
    /// Abscisses des points de passage et des sections de talus.
    pub passages: Vec<f64>,
    pub sections: Vec<[f64; 2]>,
}

#[derive(Clone, Debug)]
struct Profil { s: f64, x: f64, y: f64, a: f64, /// Courbure, et pentes transversales vers la gauche et la droite.
    k: f64, devers: [f64; 2], /// Rives gauche et droite, surlargeur comprise.
    rive: [f64; 2], /// Profil arrêté par une autre branche de l'axe.
    borne: [bool; 2], /// Pentes de déblai et de remblai de chaque côté, et section dont chacune vient.
    talus: [[f64; 2]; 2], section: [[Option<usize>; 2]; 2], tn: Vec<P>, decape: Vec<P>, z_tn: f64 }

/// Dernier projet calculé, pour lire ses profils en travers.
pub struct Etude { profils: Vec<Profil>, z: Vec<(f64, f64)>, pub reglages: Reglages, pub sections: Vec<SectionTalus>, pub volumes: Volumes, pub couches: Vec<Metre>, /// Axe en plan et ligne rouge exacts, droites et courbes alternées.
    pub axe: Axe, pub long: Vec<SommetLong>, pub stations: Vec<Station>, pub tabulation: Vec<Tabule> }

#[derive(Serialize)]
pub struct Travers { pub s: f64, pub z: f64, pub tn: Vec<P2>, pub projet: Vec<P2>, pub arase: Vec<P2>, pub couches: Vec<Nappe>, pub deblai: f64, pub remblai: f64 }

/// Une couche en coupe : contour fermé, déport et altitude.
#[derive(Serialize)]
pub struct Nappe { pub nom: String, pub rang: Option<usize>, pub contour: Vec<P2> }

// ---------------------------------------------------------------- axe

/// Virage à tracer. Des sommets trop proches pour porter chacun leur courbe n'en forment qu'un : la voie arrive
/// dans l'alignement du premier (`a`) et repart dans celui du dernier (`b`).
#[derive(Clone)]
struct Virement { membres: Vec<usize>, a: P2, b: P2 }

fn moins(a: P2, b: P2) -> P2 { [a[0] - b[0], a[1] - b[1]] }
fn scal(a: P2, b: P2) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn norme2(a: P2) -> f64 { a[0].hypot(a[1]) }
fn unite(a: P2) -> P2 { let l = norme2(a).max(1e-9); [a[0] / l, a[1] / l] }
fn tourner(a: P2, t: f64) -> P2 { let (s, c) = t.sin_cos(); [a[0] * c - a[1] * s, a[0] * s + a[1] * c] }
fn vers(a: P2, u: P2, l: f64) -> P2 { [a[0] + u[0] * l, a[1] + u[1] * l] }
/// Angle signé de `a` à `b`, positif vers la gauche.
fn virer(a: P2, b: P2) -> f64 { (a[0] * b[1] - a[1] * b[0]).atan2(scal(a, b)) }

/// Boucle d'un lacet : centre, sens (1 à gauche, -1 à droite) et rayon.
#[derive(Clone, Copy)]
struct Boucle { c: P2, sens: f64, r: f64 }

/// Alignement entre deux virages : de `a` à `b`, dans la direction `t`, sur la longueur `l` (négative : impossible).
#[derive(Clone, Copy)]
struct Alignement { a: P2, b: P2, t: P2, l: f64 }

/// Droite tangente à deux cercles parcourus chacun dans son sens ; un point est un cercle de rayon nul.
fn tangente_commune((c1, q1): (P2, f64), (c2, q2): (P2, f64)) -> Alignement {
    let (d, q) = (moins(c2, c1), q2 - q1);
    let l2 = scal(d, d) - q * q;
    if l2 <= 0.0 { return Alignement { a: c1, b: c2, t: unite(d), l: -1.0 }; }
    let l = l2.sqrt();
    let t = tourner(unite(d), -q.atan2(l));
    let gauche = [-t[1], t[0]];
    Alignement { a: vers(c1, gauche, -q1), b: vers(c2, gauche, -q2), t, l }
}

/// Virage au dessin : angle signé, et distance du premier sommet au croisement des deux alignements.
fn dessin(v: &Virement, t1: P2, t2: P2) -> (f64, f64) {
    let corde = moins(v.b, v.a);
    if norme2(corde) < 1e-6 { return (virer(t1, t2), 0.0); }
    (virer(t1, corde) + virer(corde, t2), (corde[0] * t2[1] - corde[1] * t2[0]) / (t1[0] * t2[1] - t1[1] * t2[0]))
}

/// Lacet, si un simple raccordement couperait trop loin des sommets. La boucle va jusqu'au point le plus loin, à égale
/// distance des deux branches dessinées ; si elles sont plus écartées qu'elle, elle grandit jusqu'à les toucher.
fn boucler(v: &Virement, p: &[SommetProjet], de: P2, a: P2, r: f64) -> Option<Boucle> {
    let (t1, t2) = (unite(moins(v.a, de)), unite(moins(a, v.b)));
    let (phi, l) = dessin(v, t1, t2);
    let (sens, angle) = (if phi < 0.0 { -1.0 } else { 1.0 }, phi.abs());
    if angle < PI / 2.0 || angle < 2.9 && r * (angle / 2.0).tan() - l < 1.7 * r { return None; }
    let u = unite(moins(t2, t1));
    let w = [-u[1], u[0]];
    let dehors = |t: P2| [sens * t[1], -sens * t[0]];
    let (o1, o2) = (dehors(t1), dehors(t2));
    let bout = v.membres.iter().map(|i| -scal([p[*i].x, p[*i].y], u)).fold(f64::MIN, f64::max);
    let ecart = moins(o2, o1);
    let poser = |r: f64| {
        let a = r - bout;
        let b = (scal(v.b, o2) - scal(v.a, o1) - a * scal(u, ecart)) / scal(w, ecart);
        let c = [a * u[0] + b * w[0], a * u[1] + b * w[1]];
        (c, scal(moins(v.a, c), o1))
    };
    let (d0, d1) = (poser(0.0).1, poser(1.0).1);
    let r = if d0 + r * (d1 - d0) > r { (d0 / (1.0 - (d1 - d0)).max(0.05)).max(r) } else { r };
    Some(Boucle { c: poser(r).0, sens, r })
}

/// Sous cet angle (rad), deux alignements n'en font qu'un.
const ALIGNE: f64 = 1e-3;

/// Raccordement simple entre deux alignements : clothoïde, angle, distance au croisement, longueurs prises de part et d'autre.
struct Simple { lc: f64, angle: f64, l: f64, avant: f64, apres: f64 }

fn simple(v: &Virement, p: &[SommetProjet], t1: P2, t2: P2, r: f64, g: &Reglages) -> Simple {
    let (phi, l) = dessin(v, t1, t2);
    let angle = phi.abs();
    if angle < ALIGNE { return Simple { lc: 0.0, angle: 0.0, l: 0.0, avant: 0.0, apres: 0.0 }; }
    // La partie circulaire garde au moins un cinquième du développement.
    let lc = v.membres.iter().find_map(|i| p[*i].lc).unwrap_or_else(|| g.clothoide(r)).clamp(0.0, 0.66 * angle * r);
    let t = tangente(r, lc, angle);
    Simple { lc, angle, l, avant: t - l, apres: t - scal(moins(v.b, vers(v.a, t1, l)), t2) }
}

/// Rayon de l'arc tangent à l'alignement `k` et à ses deux voisins, si ses deux virages sont simples, sans clothoïde et du même côté.
fn arc_commun(v1: &Virement, v2: &Virement, (b, a): &(Vec<Option<Boucle>>, Vec<Alignement>), k: usize, p: &[SommetProjet], g: &Reglages) -> Option<f64> {
    if b[k - 1].is_some() || b[k].is_some() || v1.membres.len() + v2.membres.len() != 2 || a[k].l <= 0.0 { return None; }
    let (f1, f2) = (virer(a[k - 1].t, a[k].t), virer(a[k].t, a[k + 1].t));
    if f1 * f2 <= 0.0 || f1.abs().min(f2.abs()) < ALIGNE { return None; }
    let r = a[k].l / ((f1.abs() / 2.0).tan() + (f2.abs() / 2.0).tan());
    [v1, v2].iter().all(|q| p[q.membres[0]].lc.unwrap_or_else(|| g.clothoide(r)) == 0.0).then_some(r)
}

/// Axe qui passe toujours, sans jamais descendre sous le rayon minimal : un rayon trop grand pour sa place se réduit,
/// deux virages trop proches se fondent en un seul, et un bout trop court s'allonge jusqu'à la fin de sa courbe.
/// Les branches d'un lacet pivotent pour arriver tangentes à la boucle, sans contre-courbe.
fn batir_axe(p: &[SommetProjet], g: &Reglages) -> Option<(Axe, Vec<Raccord>)> {
    let n = g.norme();
    let (mut debut, mut fin) = ([p.first()?.x, p.first()?.y], [p.last()?.x, p.last()?.y]);
    if p.len() < 2 || norme2(moins(fin, debut)) < 0.5 && p.len() == 2 { return None; }
    let mut v: Vec<Virement> = (1..p.len() - 1).map(|i| { let q = [p[i].x, p[i].y]; Virement { membres: vec![i], a: q, b: q } }).collect();
    // Points confondus avec un bout ou entre eux.
    v.retain(|q| norme2(moins(q.a, debut)) > 0.5 && norme2(moins(q.a, fin)) > 0.5);
    v.dedup_by(|b, a| norme2(moins(a.b, b.a)) < 0.5);
    let demande = |q: &Virement| q.membres.iter().filter_map(|i| p[*i].r).reduce(f64::max).map(|r| r.max(n.r_min));
    let developpement = n.seconde * if matches!(g.voie, TypeVoie::R1 | TypeVoie::R2) { 3.0 } else { 1.0 };
    // Boucles et alignements pour des rayons donnés.
    type Ligne = (Vec<Option<Boucle>>, Vec<Alignement>);
    let lignes = |v: &[Virement], debut: P2, fin: P2, r: &[f64]| -> Ligne {
        let m = v.len();
        let b: Vec<_> = (0..m).map(|k| boucler(&v[k], p, if k == 0 { debut } else { v[k - 1].b }, v.get(k + 1).map_or(fin, |q| q.a), r[k])).collect();
        let cercle = |k: usize, sortie: bool| b[k].map_or((if sortie { v[k].b } else { v[k].a }, 0.0), |q| (q.c, q.sens * q.r));
        let a = (0..=m).map(|k| tangente_commune(if k == 0 { (debut, 0.0) } else { cercle(k - 1, true) }, if k == m { (fin, 0.0) } else { cercle(k, false) })).collect();
        (b, a)
    };
    let (rayons, boucles, aligne) = 'essai: loop {
        let m = v.len();
        let depart = lignes(&v, debut, fin, &vec![n.r_min; m]).0;
        let mut rayons: Vec<f64> = (0..m).map(|k| demande(&v[k]).unwrap_or_else(|| if depart[k].is_some() { n.r_min } else {
            let (de, a) = (if k == 0 { debut } else { v[k - 1].b }, v.get(k + 1).map_or(fin, |q| q.a));
            let angle = dessin(&v[k], unite(moins(v[k].a, de)), unite(moins(a, v[k].b))).0.abs();
            n.r_conseil.max(rond(developpement / angle.max(ALIGNE)))
        })).collect();
        for _ in 0..4 {
            for k in 0..=m {
                // Ce qui manque à l'alignement `k` quand ses deux virages prennent la part `t` de leur rayon au-dessus du minimum.
                let manque = |t: f64, droite: f64, rayons: &[f64]| {
                    let mut r = rayons.to_vec();
                    for i in [k.checked_sub(1), (k < m).then_some(k)].into_iter().flatten() { r[i] = n.r_min + t * (r[i] - n.r_min); }
                    let (b, a) = lignes(&v, debut, fin, &r);
                    // Entre une boucle et la suite, de quoi changer de dévers et de largeur.
                    let avant = if k == 0 { 0.0 } else if b[k - 1].is_some() { 0.15 * r[k - 1] } else { simple(&v[k - 1], p, a[k - 1].t, a[k].t, r[k - 1], g).apres };
                    let apres = if k == m { 0.0 } else if b[k].is_some() { 0.15 * r[k] } else { simple(&v[k], p, a[k].t, a[k + 1].t, r[k], g).avant };
                    if a[k].l < 0.0 { f64::MAX } else { avant + apres + droite - a[k].l * 0.9999 }
                };
                // Deux courbes ne se suivent jamais : une seconde de droite entre elles, un tiers si la place manque.
                let plancher = n.seconde / 3.0;
                let droite = if k > 0 && k < m && manque(0.0, n.seconde, &rayons) <= 0.0 { n.seconde } else { plancher };
                if manque(1.0, droite, &rayons) <= 0.0 { continue; }
                // Deux sommets voisins du même côté, sans place pour une droite : un seul arc, tangent aux trois côtés.
                if let Some(r) = (k > 0 && k < m).then(|| arc_commun(&v[k - 1], &v[k], &lignes(&v, debut, fin, &rayons), k, p, g)).flatten() {
                    if r >= n.r_min && rayons[k - 1] >= r * 0.999 && rayons[k] >= r * 0.999 { rayons[k - 1] = r; rayons[k] = r; continue; }
                }
                let reste = manque(0.0, droite, &rayons);
                if reste > 0.0 {
                    // Même au minimum, pas la place : deux virages voisins se fondent, un bout de l'axe s'allonge.
                    if k > 0 && k < m {
                        let suivant = v.remove(k);
                        v[k - 1].membres.extend(suivant.membres);
                        v[k - 1].b = suivant.b;
                        fondre(&mut v, p, debut, fin);
                    } else {
                        let plus = if reste == f64::MAX { n.r_min / 2.0 } else { reste * 1.01 + 0.05 };
                        if k == 0 { debut = vers(debut, unite(moins(debut, v[0].a)), plus); } else { fin = vers(fin, unite(moins(fin, v[m - 1].b)), plus); }
                    }
                    continue 'essai;
                }
                let (mut bas, mut haut) = (0.0, 1.0);
                for _ in 0..12 { let t = (bas + haut) / 2.0; if manque(t, droite, &rayons) <= 0.0 { bas = t; } else { haut = t; } }
                for i in [k.checked_sub(1), (k < m).then_some(k)].into_iter().flatten() { rayons[i] = (n.r_min + bas * (rayons[i] - n.r_min)).floor().max(n.r_min); }
            }
        }
        let (b, a) = lignes(&v, debut, fin, &rayons);
        break (rayons, b, a);
    };
    let droit = |q: P2| Sommet { x: q[0], y: q[1], r: 0.0, lc: 0.0 };
    let mut polygone = vec![droit(debut)];
    let nul = |s: f64, meneur: usize| Raccord { s, r: 0.0, lc: 0.0, sl: 0.0, lacet: false, centre: None, demi: 0.0, serre: false, reduit: false, meneur };
    let mut raccords: Vec<Raccord> = (0..p.len()).map(|_| nul(0.0, 0)).collect();
    let mut rangs = Vec::new();
    for (k, q) in v.iter().enumerate() {
        let (e, s) = (aligne[k], aligne[k + 1]);
        let mut raccord = nul(0.0, q.membres[q.membres.len() / 2]);
        if let Some(b) = boucles[k] {
            let total = (b.sens * virer(e.t, s.t)).rem_euclid(2.0 * PI);
            let tours = (total / 1.8).ceil().max(1.0);
            let part = total / tours;
            rangs.push(polygone.len() + tours as usize / 2);
            for j in 0..tours as usize {
                let m = vers(b.c, tourner(unite(moins(e.b, b.c)), b.sens * (j as f64 + 0.5) * part), b.r / (part / 2.0).cos());
                polygone.push(Sommet { x: m[0], y: m[1], r: b.r, lc: 0.0 });
            }
            // Écart des branches là où finit la plus courte.
            let l = e.l.min(s.l);
            let ecart = norme2(moins(vers(e.b, e.t, -l), vers(s.a, s.t, l))).min(2.0 * b.r);
            raccord = Raccord { r: b.r, lacet: true, centre: Some(b.c), demi: b.r * total / 2.0, serre: ecart < g.chaussee + 2.0 * g.accotement, ..raccord };
        } else {
            let t = simple(q, p, e.t, s.t, rayons[k], g);
            let r = if t.angle > 0.0 { rayons[k] } else { 0.0 };
            let x = vers(q.a, e.t, t.l);
            // Un sommet dans l'alignement de ses voisins ne coupe pas la droite.
            rangs.push(if r > 0.0 { polygone.len() } else { usize::MAX });
            if r > 0.0 { polygone.push(Sommet { x: x[0], y: x[1], r, lc: t.lc }); }
            raccord = Raccord { r, lc: t.lc, ..raccord };
        }
        raccord.sl = if raccord.r > 0.0 { q.membres.iter().find_map(|i| p[*i].sl).unwrap_or_else(|| g.surlargeur(raccord.r)).max(0.0) } else { 0.0 };
        raccord.reduit = demande(q).is_some_and(|d| raccord.r > 0.0 && raccord.r < 0.995 * d);
        for i in &q.membres { raccords[*i] = raccord.clone(); }
    }
    polygone.push(droit(fin));
    let axe = Axe::depuis_polygone(&polygone).ok()?;
    for (q, rang) in v.iter().zip(rangs) { for i in &q.membres { raccords[*i].s = axe.milieux().get(rang).copied().unwrap_or_else(|| axe.projeter(Point { x: q.a[0], y: q.a[1] }).0); } }
    raccords[p.len() - 1] = nul(axe.longueur(), p.len() - 1);
    Some((axe, raccords))
}

/// Un groupe qui tourne d'abord d'un côté puis de l'autre n'est pas un virage : ses sommets se réduisent à leur milieu.
fn fondre(v: &mut [Virement], p: &[SommetProjet], debut: P2, fin: P2) {
    for k in 0..v.len() {
        if norme2(moins(v[k].b, v[k].a)) < 1e-6 { continue; }
        let (de, a) = (if k == 0 { debut } else { v[k - 1].b }, v.get(k + 1).map_or(fin, |q| q.a));
        let q = &mut v[k];
        let corde = moins(q.b, q.a);
        if virer(moins(q.a, de), corde) * virer(corde, moins(a, q.b)) > 0.0 { continue; }
        let m = q.membres.iter().fold([0.0; 2], |s, i| [s[0] + p[*i].x, s[1] + p[*i].y]);
        let m = m.map(|c| c / q.membres.len() as f64);
        (q.a, q.b) = (m, m);
    }
}

/// Arc de l'axe, avec le dévers et la surlargeur qu'il demande et les longueurs pour les prendre.
struct Virage { s0: f64, s1: f64, k: f64, entree: f64, sortie: f64, devers: Option<f64>, sl: f64 }

/// Dévers et surlargeur se prennent sur la clothoïde ; sans elle, dans l'alignement voisin.
fn virages(axe: &Axe, raccords: &[Raccord], g: &Reglages) -> Vec<Virage> {
    let e = axe.elements();
    let mut out: Vec<Virage> = Vec::new();
    for (i, x) in e.iter().enumerate().filter(|(_, x)| x.k0 == x.k1 && x.k0 != 0.0) {
        let (r, fin) = (1.0 / x.k0.abs(), x.s + x.l);
        let clothoide = |j: Option<usize>| j.and_then(|j| e.get(j)).filter(|y| y.k0 != y.k1).map(|y| y.l);
        let sans = g.transition(r);
        let sortie = clothoide(Some(i + 1)).unwrap_or(sans);
        if let Some(v) = out.last_mut().filter(|v| (v.k - x.k0).abs() < 1e-9 && x.s - v.s1 < 1e-3) { (v.s1, v.sortie) = (fin, sortie); continue; }
        let entree = clothoide(i.checked_sub(1)).unwrap_or(sans);
        out.push(Virage { s0: x.s, s1: fin, k: x.k0, entree, sortie, devers: g.devers_courbe(r), sl: g.surlargeur(r) });
    }
    for v in &mut out {
        if let Some(q) = raccords.iter().find(|q| q.r > 0.0 && q.s > v.s0 - 1e-6 && q.s < v.s1 + 1e-6) { v.sl = q.sl; }
    }
    // Deux virages rapprochés se partagent la distance qui les sépare.
    for i in 1..out.len() {
        let (libre, total) = (out[i].s0 - out[i - 1].s1, out[i - 1].sortie + out[i].entree);
        if total > libre { let f = libre / total; out[i - 1].sortie *= f; out[i].entree *= f; }
    }
    out
}

/// Abscisses des profils de calcul : limites d'éléments, un pas qui se resserre dans les petits rayons, et les abscisses demandées.
fn abscisses(axe: &Axe, demandees: &[f64]) -> Vec<f64> {
    let pas = (axe.longueur() / 300.0).clamp(5.0, 20.0);
    let mut out = vec![0.0];
    for e in axe.elements() {
        let r = 1.0 / e.k0.abs().max(e.k1.abs()).max(1e-9);
        // Un centimètre d'écart au plus entre un arc et sa corde.
        let n = (e.l / pas.min((0.08 * r).sqrt().max(0.8))).ceil();
        out.extend((1..=n as usize).map(|i| e.s + e.l * i as f64 / n));
    }
    out.dedup_by(|b, a| *b - *a < 0.05);
    let fin = out[out.len() - 1];
    out.retain(|s| *s == 0.0 || *s == fin || demandees.iter().all(|d| (d - s).abs() > 0.3));
    out.extend(demandees.iter().filter(|s| **s > 0.01 && **s < fin - 0.01));
    out.sort_by(f64::total_cmp);
    out.dedup_by(|b, a| *b - *a < 1e-3);
    out
}

/// Endroit d'un peigne : abscisse, point de passage, points caractéristiques.
#[derive(Clone, Debug)]
struct Peigne { s: f64, passage: Option<usize>, nature: String }

/// Points à moins de cette distance : un seul peigne (m).
const CONFONDUS: f64 = 0.1;

/// Peignes de l'axe : bouts, points de passage, points caractéristiques du plan puis du profil en long, et intermédiaires.
fn tabuler(axe: &Axe, passages: &[f64], long: &[SommetLong], t: &Tabulation) -> Vec<Peigne> {
    let l = axe.longueur();
    let mut out: Vec<Peigne> = Vec::new();
    let mut poser = |s: f64, passage: Option<usize>, nature: &str| {
        if !(0.0..=l).contains(&s) { return; }
        match out.iter_mut().find(|q| (q.s - s).abs() < CONFONDUS) {
            None => out.push(Peigne { s, passage, nature: nature.into() }),
            Some(q) => {
                q.passage = q.passage.or(passage);
                if !q.nature.to_lowercase().contains(&nature.to_lowercase()) { q.nature = format!("{}, {}", q.nature, nature.to_lowercase()); }
            }
        }
    };
    poser(0.0, None, "Origine");
    poser(l, None, "Fin");
    for (i, s) in passages.iter().enumerate() { poser(*s, Some(i), "Point de passage"); }
    if t.plan {
        let clothoide = |e: &Element| e.k0 != e.k1;
        for w in axe.elements().windows(2) {
            let nature = if clothoide(&w[1]) { if w[0].k0 == 0.0 { "Début de clothoïde" } else { "Fin d'arc" } } else if w[1].k0 != 0.0 { "Début d'arc" } else if clothoide(&w[0]) { "Fin de clothoïde" } else { "Fin d'arc" };
            poser(w[1].s, None, nature);
        }
    }
    if t.milieux { for e in axe.elements().iter().filter(|e| e.k0 == e.k1 && e.k0 != 0.0) { poser(e.s + e.l / 2.0, None, "Milieu d'arc"); } }
    for c in (0..long.len()).filter_map(|i| cercle(long, i)) {
        if t.long { poser(c.de, None, "Début de raccordement"); poser(c.a, None, "Fin de raccordement"); }
        if let Some((s, haut)) = c.extremum().filter(|_| t.extremes) { poser(s, None, if haut { "Point haut" } else { "Point bas" }); }
    }
    out.sort_by(|a, b| a.s.total_cmp(&b.s));
    if t.pas >= 1.0 {
        let entre: Vec<Peigne> = out.windows(2).flat_map(|w| {
            let (a, b) = (w[0].s, w[1].s);
            (1..).map(move |k| a + k as f64 * t.pas).take_while(move |s| b - s >= t.mini.max(CONFONDUS)).map(|s| Peigne { s, passage: None, nature: String::new() })
        }).collect();
        out.extend(entre);
        out.sort_by(|a, b| a.s.total_cmp(&b.s));
    }
    out
}

/// Pentes transversales et rives, à gauche et à droite de l'axe.
fn plateforme(g: &Reglages, virages: &[Virage], s: f64) -> ([f64; 2], [f64; 2]) {
    let part = |v: &Virage| {
        let (d, l) = if s < v.s0 { (v.s0 - s, v.entree) } else { (s - v.s1, v.sortie) };
        if d <= 1e-6 { 1.0 } else if d < l { 1.0 - d / l } else { 0.0 }
    };
    let (mut pentes, mut rives) = ([-g.devers; 2], [g.chaussee / 2.0; 2]);
    let Some((v, t)) = virages.iter().map(|v| (v, part(v))).max_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, t)| *t > 0.0) else { return (pentes, rives) };
    let (interieur, exterieur) = if v.k > 0.0 { (0, 1) } else { (1, 0) };
    rives[interieur] += v.sl * t;
    if let Some(plein) = v.devers {
        // Le côté extérieur se relève d'abord ; l'intérieur le suit une fois sa propre pente atteinte.
        pentes[exterieur] += (plein + g.devers) * t;
        pentes[interieur] = -g.devers.max(pentes[exterieur]);
    }
    (pentes, rives)
}

fn lire_profils(axe: &Axe, virages: &[Virage], relief: &Relief, d: &Demande, sections: &[[f64; 2]], demandees: &[f64]) -> Option<Vec<Profil>> {
    let g = &d.reglages;
    let reperes: Vec<_> = abscisses(axe, demandees).into_iter().map(|s| (s, axe.en(s))).collect();
    reperes.iter().map(|&(s, q)| {
        let (sin, cos) = q.a.sin_cos();
        // Un profil s'arrête où une autre partie de l'axe devient plus proche : centre d'une courbe, ou mi-distance d'une autre branche.
        let mut limite = [(f64::MAX, false); 2];
        for &(s2, o) in &reperes {
            let (dx, dy) = (o.x - q.x, o.y - q.y);
            let travers = dx * sin - dy * cos;
            if travers.abs() < 1e-6 { continue; }
            let d = (dx * dx + dy * dy) / (2.0 * travers.abs());
            let branche = (s2 - s).abs() > 4.0 * d;
            let d = if branche { d } else { 0.95 * d };
            let cote = &mut limite[usize::from(travers > 0.0)];
            if d < cote.0 { *cote = (d, branche); }
        }
        let lire = |d: f64| relief.altitude(q.x + d * sin, q.y - d * cos).map(|z| P { d, z });
        let centre = lire(0.0)?;
        let bras = |sens: f64, max: f64| -> Vec<P> {
            (1..=PORTEE).map(|i| i as f64).take_while(|d| *d < max).chain((max < PORTEE as f64).then_some(max)).map_while(|d| lire(sens * d)).collect()
        };
        let mut tn = bras(-1.0, limite[0].0);
        tn.reverse();
        tn.push(centre);
        tn.extend(bras(1.0, limite[1].0));
        let decape = tn.iter().map(|p| P { d: p.d, z: p.z - g.decapage }).collect();
        let (devers, rive) = plateforme(g, virages, s);
        let section = [0, 1].map(|c| [0, 1].map(|n| (0..sections.len()).rev().find(|i| {
            let (b, t) = (sections[*i], &d.sections[*i]);
            s > b[0] - 1e-3 && s < b[1] + 1e-3 && if c == 0 { t.gauche } else { t.droite } && t.talus(n).is_some()
        })));
        let talus = section.map(|s| [0, 1].map(|n| s[n].and_then(|i| d.sections[i].talus(n)).map_or([g.talus_deblai, g.talus_remblai][n], |t| t.p)));
        Some(Profil { s, x: q.x, y: q.y, a: q.a, k: q.k, devers, rive, borne: limite.map(|l| l.1), talus, section, tn, decape, z_tn: centre.z })
    }).collect()
}

// ---------------------------------------------------------------- ligne rouge

/// Point tenu de la ligne rouge : virage ou point de passage.
struct Tenu { s: f64, demi: f64, max: f64, z: Option<f64>, p: Option<f64>, rv: Option<f64>, sommet: Option<usize>, passage: Option<usize>, /// Sommet qui porte la pente de la suite.
    dernier: Option<usize> }

fn pente_lacet(r: &Raccord, g: &Reglages, n: &Norme) -> f64 {
    g.pente_lacet.unwrap_or(n.pente * ((r.r - g.chaussee / 2.0 - r.sl) / r.r).max(0.3))
}

/// Virages et points de passage, dans l'ordre. Un point de passage au droit d'un virage lui donne son altitude et sa pente.
fn tenus(raccords: &[Raccord], passages: &[f64], d: &Demande, n: &Norme, bouts: [f64; 2]) -> Vec<Tenu> {
    let g = &d.reglages;
    let p = &d.sommets;
    let mut out: Vec<Tenu> = (0..raccords.len()).filter(|i| raccords[*i].meneur == *i).map(|i| {
        let r = &raccords[i];
        let membres = || (0..p.len()).filter(|j| raccords[*j].meneur == i);
        let bout = if !g.extremites { None } else if i == 0 { Some(bouts[0]) } else if i + 1 == p.len() { Some(bouts[1]) } else { None };
        let dernier = membres().next_back();
        Tenu {
            s: r.s, demi: r.demi, max: if r.lacet { pente_lacet(r, g, n) } else { n.pente }, z: membres().find_map(|j| p[j].z).or(bout),
            p: dernier.and_then(|j| p[j].p), rv: membres().find_map(|j| p[j].rv), sommet: Some(i), passage: None, dernier,
        }
    }).collect();
    for (i, s) in passages.iter().enumerate() {
        let q = &d.passages[i];
        if let Some(t) = out.iter_mut().find(|t| (t.s - s).abs() < 1.0) {
            t.z = q.z.or(t.z);
            t.p = q.p.or(t.p);
            t.rv = q.rv.or(t.rv);
            t.passage = t.passage.or(Some(i));
        } else { out.push(Tenu { s: *s, demi: 0.0, max: n.pente, z: q.z, p: q.p, rv: q.rv, sommet: None, passage: Some(i), dernier: None }); }
    }
    out.sort_by(|a, b| a.s.total_cmp(&b.s));
    out
}

/// Points de la ligne rouge : points tenus, bouts des lacets, et points intermédiaires sur les longues sections libres.
/// Par tronçon : point tenu dont il part, et pente limite, prise au bord interne dans un lacet.
#[derive(Clone)]
struct Ossature { s: Vec<f64>, /// Rayon saisi, sinon ceux de la norme.
    rv: Vec<Option<f64>>, tenu: Vec<Option<usize>>, origine: Vec<usize>, max: Vec<f64>, coord: Coordination }

/// Ce que l'axe en plan demande au profil en long.
#[derive(Clone, Default)]
struct Coordination { /// Rayons à atteindre, par abscisse de rupture de pente.
    rayons: Vec<(f64, f64)>, /// Zones où la route monte (1) ou descend (-1), pour en chasser un point haut, et rupture à y ajouter.
    sens: Vec<([f64; 2], f64, f64)>, /// Virages, où les ruptures de pente sont préférées.
    virages: Vec<Courbe> }

/// Virage, clothoïdes comprises, et rayon de son arc.
#[derive(Clone, Copy, Debug)]
struct Courbe { s0: f64, s1: f64, r: f64 }

fn courbes_en_plan(axe: &Axe, virages: &[Virage]) -> Vec<Courbe> {
    let e = axe.elements();
    let clothoide = |f: &dyn Fn(&crate::axe::Element) -> bool| e.iter().find(|x| x.k0 != x.k1 && f(x)).map_or(0.0, |x| x.l);
    virages.iter().map(|v| Courbe {
        s0: v.s0 - clothoide(&|x| (x.s + x.l - v.s0).abs() < 1e-3), s1: v.s1 + clothoide(&|x| (x.s - v.s1).abs() < 1e-3), r: 1.0 / v.k.abs(),
    }).collect()
}

/// Rayon en long à donner sur un virage : 6 fois son rayon s'il fait moins de 1 500 m (ARP 2022).
fn rayon_coordonne(c: &Courbe) -> f64 { if c.r < 1500.0 { 6.0 * c.r } else { 0.0 } }

/// Zones où un point haut cache l'entrée d'un virage de moins de 300 m, dans chaque sens : trois secondes avant l'entrée, et juste après.
/// Un virage voisin l'arrête : la route y est déjà lente.
fn zones_cachees(c: &[Courbe], n: &Norme) -> Vec<(usize, [f64; 2])> {
    (0..c.len()).filter(|i| c[*i].r < 300.0 && (c[*i].s1 - c[*i].s0) / c[*i].r > 0.1).flat_map(|i| {
        let q = c[i];
        let (d, t) = (3.0 * n.seconde, ((q.s1 - q.s0) / 4.0).min(10.0));
        let milieu = |j: Option<usize>, defaut: f64| j.and_then(|j| c.get(j)).map_or(defaut, |q| (q.s0 + q.s1) / 2.0);
        [(i, [(q.s0 - d).max(milieu(i.checked_sub(1), 0.0)), q.s0 + t]), (i, [q.s1 - t, (q.s1 + d).min(milieu(Some(i + 1), f64::MAX))])]
    }).collect()
}

/// Défaut de coordination entre le plan et le profil en long.
enum Defaut { /// Cercle au point `i`, et rayon qu'il lui faudrait dans le virage `c`.
    Rayon { i: usize, r: f64, c: usize }, /// Point haut dans la zone d'entrée du virage `c`.
    PointHaut { s: f64, zone: [f64; 2], c: usize } }

fn defauts(pl: &[SommetLong], c: &[Courbe], n: &Norme) -> Vec<Defaut> {
    let zones = zones_cachees(c, n);
    let pente = |i: usize| (pl[i + 1].z - pl[i].z) / (pl[i + 1].s - pl[i].s);
    let mut out = Vec::new();
    for i in 1..pl.len().max(1) - 1 {
        let Some(q) = cercle(pl, i) else { continue };
        if (pente(i) - pente(i - 1)).abs() < 5e-3 { continue; }
        // Le virage qui couvre une part notable du cercle, le plus exigeant s'ils sont plusieurs.
        let pris = (0..c.len()).filter(|k| c[*k].s1.min(q.a) - c[*k].s0.max(q.de) > 0.2 * (q.a - q.de)).max_by(|a, b| rayon_coordonne(&c[*a]).total_cmp(&rayon_coordonne(&c[*b])));
        if let Some(k) = pris { let r = rayon_coordonne(&c[k]); if pl[i].r < 0.99 * r { out.push(Defaut::Rayon { i, r, c: k }); } }
        if let Some((s, true)) = q.extremum() {
            if let Some((k, zone)) = zones.iter().find(|(_, z)| s > z[0] && s < z[1]) { out.push(Defaut::PointHaut { s, zone: *zone, c: *k }); }
        }
    }
    out
}

/// Pertes de tracé : la route devant le conducteur disparaît derrière une bosse, puis réapparaît plus loin, trop près de lui.
/// L'oeil est à 1,10 m ; une route cachée de moins de 0,50 m compte comme vue. On ne regarde qu'à peu près droit devant.
fn pertes(cotes: &[(f64, f64, f64)], n: &Norme) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    let m = cotes.len();
    for sens in [1.0, -1.0] {
        let q = |i: usize| cotes[if sens > 0.0 { i } else { m - 1 - i }];
        for i in 0..m {
            let (s0, z0, a0) = q(i);
            let (mut rase, mut cache) = (f64::MIN, None);
            for j in i + 1..m {
                let (s, z, a) = q(j);
                let d = (s - s0).abs();
                if d > n.perte || (a - a0).sin().abs() > 0.26 || (a - a0).cos() < 0.0 { break; }
                if d < 1.0 { continue; }
                let vue = (z - z0 - 1.10) / d;
                if vue < rase { if (rase - vue) * d > 0.5 { cache = cache.or(Some(s)); } continue; }
                if let Some(c) = cache { if out.iter().all(|o| (o - c).abs() > 100.0) { out.push(c); } break; }
                rase = vue;
            }
        }
    }
    out
}

fn ossature(t: &[Tenu], n: &Norme, coord: Coordination) -> Ossature {
    let mut o = Ossature { s: vec![0.0], rv: Vec::new(), tenu: vec![Some(0)], origine: Vec::new(), max: Vec::new(), coord };
    for i in 0..t.len() - 1 {
        let (a, b) = (&t[i], &t[i + 1]);
        let (mut s0, mut s1) = (a.s + a.demi, b.s - b.demi);
        if a.p.is_some() || s1 - s0 < 5.0 { (s0, s1) = (a.s, b.s); }
        let mut poser = |s: f64, max: f64| { o.s.push(s); o.tenu.push(None); o.origine.push(i); o.max.push(max); };
        if s0 > a.s { poser(s0, a.max); }
        let parts = if a.p.is_some() { 1 } else { ((s1 - s0) / n.pas_long).round().max(1.0) as usize };
        for j in 1..=parts { poser(s0 + (s1 - s0) * j as f64 / parts as f64, n.pente); }
        if s1 < b.s { poser(b.s, b.max); }
        *o.tenu.last_mut().unwrap() = Some(i + 1);
    }
    for (_, _, x) in o.coord.sens.clone() {
        let j = o.s.partition_point(|s| *s <= x).saturating_sub(1).min(o.origine.len() - 1);
        if t[o.origine[j]].p.is_some() || x - o.s[j] < 5.0 || o.s[j + 1] - x < 5.0 { continue; }
        o.s.insert(j + 1, x); o.tenu.insert(j + 1, None); o.origine.insert(j + 1, o.origine[j]); o.max.insert(j + 1, o.max[j]);
    }
    o.rv = o.tenu.iter().map(|m| m.and_then(|m| t[m].rv)).collect();
    o
}

impl Ossature {
    /// Efface la rupture `j` : ses deux tronçons n'en font qu'un.
    fn retirer(&mut self, j: usize) {
        self.s.remove(j); self.rv.remove(j); self.tenu.remove(j); self.origine.remove(j);
        let m = self.max.remove(j);
        self.max[j - 1] = self.max[j - 1].min(m);
    }

    /// Rayon voulu au point `i` pour un changement de pente `dp`.
    fn rayon(&self, i: usize, dp: f64, n: &Norme) -> f64 {
        let plan = self.coord.rayons.iter().filter(|q| (q.0 - self.s[i]).abs() < 0.5).map(|q| q.1).fold(0.0, f64::max);
        self.rv[i].unwrap_or(if dp < 0.0 { n.saillant } else { n.rentrant }.max(plan))
    }

    /// Sens de pente voulu sur le tronçon `j` : 1, -1, ou 0 s'il est libre.
    fn sens(&self, j: usize) -> f64 { self.coord.sens.iter().find(|(z, ..)| self.s[j + 1].min(z[1]) - self.s[j].max(z[0]) > 1.0).map_or(0.0, |q| q.1) }

    /// Changement de pente trop faible pour garder la rupture `j` ; hors des virages, il en faut davantage.
    fn negligeable(&self, j: usize, n: &Norme) -> f64 { if !n.coordonne || self.coord.virages.iter().any(|c| self.s[j] > c.s0 - 5.0 && self.s[j] < c.s1 + 5.0) { 5e-3 } else { 0.015 } }
}

/// Garde les seules ruptures de pente utiles : celles que rien n'impose et qui changent la pente de moins de 0,5 % s'effacent,
/// la plus faible d'abord. Deux pentes égales ne se suivent donc pas. Rend faux si rien n'a changé.
fn simplifier(o: &mut Ossature, t: &[Tenu], profils: &[Profil], h: f64, norme: &Norme, mut fleche: Vec<f64>) -> bool {
    let avant = o.s.len();
    loop {
        let z = ligne_rouge(o, t, profils, h, norme, &fleche);
        let pente = |i: usize| (z[i + 1] - z[i]) / (o.s[i + 1] - o.s[i]);
        let libre = |j: &usize| t[o.origine[*j]].p.is_none() && t[o.origine[*j - 1]].p.is_none() && o.tenu[*j].is_none_or(|i| t[i].z.is_none() && t[i].rv.is_none());
        let faible = (1..z.len() - 1).filter(libre).map(|j| (j, (pente(j) - pente(j - 1)).abs() / o.negligeable(j, norme))).min_by(|a, b| a.1.total_cmp(&b.1));
        match faible { Some((j, dp)) if dp < 1.0 => { o.retirer(j); fleche.remove(j); } _ => return o.s.len() < avant }
    }
}

/// Altitudes qui suivent au plus près le terrain relevé de `h`, sous les contraintes : moindres carrés pondérés.
/// Ce sont celles des croisements de pentes ; `fleche` est l'écart de la route à chacun d'eux, dû au cercle.
fn ligne_rouge(o: &Ossature, t: &[Tenu], profils: &[Profil], h: f64, norme: &Norme, fleche: &[f64]) -> Vec<f64> {
    const FERME: f64 = 1e10;
    const LIMITE: f64 = 1e6;
    let n = o.s.len();
    let mut base = vec![0.0; n * (n + 1)];
    let ajouter = |m: &mut Vec<f64>, termes: &[(usize, f64)], cible: f64, poids: f64| {
        for &(i, a) in termes {
            for &(j, b) in termes { m[i * (n + 1) + j] += poids * a * b; }
            m[i * (n + 1) + n] += poids * a * cible;
        }
    };
    let z0 = profils[0].z_tn; // altitudes relatives : meilleure précision
    for (i, q) in profils.iter().enumerate() {
        let avant = if i > 0 { profils[i - 1].s } else { q.s };
        let apres = profils.get(i + 1).map_or(q.s, |q| q.s);
        let j = o.s.partition_point(|s| *s <= q.s).saturating_sub(1).min(n - 2);
        let u = (q.s - o.s[j]) / (o.s[j + 1] - o.s[j]);
        ajouter(&mut base, &[(j, 1.0 - u), (j + 1, u)], q.z_tn + h - z0, (apres - avant) / 2.0 + 1e-3);
    }
    let l = |j: usize| o.s[j + 1] - o.s[j];
    // Des ruptures de pente un peu lissées.
    for j in 1..n - 1 {
        let (a, b) = (1.0 / l(j - 1), 1.0 / l(j));
        ajouter(&mut base, &[(j - 1, a), (j, -a - b), (j + 1, b)], 0.0, 300.0 * (l(j - 1) + l(j)));
    }
    for (j, i) in o.tenu.iter().enumerate() {
        if let Some(z) = i.and_then(|i| t[i].z) { ajouter(&mut base, &[(j, 1.0)], z - fleche[j] - z0, FERME); }
    }
    let impose = |j: usize| t[o.origine[j]].p;
    for j in 0..n - 1 {
        if let Some(v) = impose(j) { ajouter(&mut base, &[(j, -1.0), (j + 1, 1.0)], v * l(j), FERME); }
    }
    // Limites, une par ligne « somme des termes ≤ seuil » : pente maximale dans les deux sens, et place de deux cercles sur chaque
    // tronçon, pour chaque combinaison de saillants et de rentrants.
    let mut limites: Vec<(Vec<(usize, f64)>, f64)> = Vec::new();
    let mut limiter = |termes: Vec<(usize, f64)>, seuil: f64| {
        let e = termes.iter().map(|q| q.1.abs()).fold(0.0, f64::max);
        limites.push((termes.into_iter().map(|(i, a)| (i, a / e)).collect(), seuil / e));
    };
    // Demi-longueur du cercle au point `i`, en fonction des altitudes voisines.
    let demi = |i: usize, sens: f64| {
        let (k, a, b) = (sens * o.rayon(i, sens, norme) / 2.0, 1.0 / l(i - 1), 1.0 / l(i));
        [(i - 1, k * a), (i, -k * (a + b)), (i + 1, k * b)]
    };
    for j in 0..n - 1 {
        // Au moins 0,5 % dans le sens voulu.
        let voulu = o.sens(j);
        if impose(j).is_none() && voulu != 0.0 { limiter(vec![(j, voulu), (j + 1, -voulu)], -5e-3 * l(j)); }
        if impose(j).is_none() { for sens in [-1.0, 1.0] { limiter(vec![(j, -sens), (j + 1, sens)], o.max[j] * l(j)); } }
        let bouts: Vec<usize> = [j, j + 1].into_iter().filter(|i| *i > 0 && *i < n - 1).collect();
        for combinaison in 0..if bouts.is_empty() { 0 } else { 1 << bouts.len() } {
            limiter(bouts.iter().enumerate().flat_map(|(k, i)| demi(*i, if combinaison >> k & 1 == 0 { 1.0 } else { -1.0 })).collect(), norme.place(l(j)));
        }
    }
    // Moindres carrés plus carré des dépassements : une fonction convexe, minimisée par Newton avec recherche linéaire.
    let depasse = |z: &[f64], (termes, seuil): &(Vec<(usize, f64)>, f64)| termes.iter().map(|(i, a)| a * z[*i]).sum::<f64>() - seuil;
    let mut z = resoudre(base.clone(), n);
    for _ in 0..60 {
        let mut m = base.clone();
        for q in limites.iter().filter(|q| depasse(&z, q) > 0.0) { ajouter(&mut m, &q.0, q.1, LIMITE); }
        let suite = resoudre(m, n);
        let d: Vec<f64> = suite.iter().zip(&z).map(|(a, b)| a - b).collect();
        // Dérivée le long du pas : négative au départ, croissante.
        let derivee = |t: f64| {
            let y: Vec<f64> = z.iter().zip(&d).map(|(z, d)| z + t * d).collect();
            let libre: f64 = (0..n).map(|i| d[i] * ((i.saturating_sub(BANDE)..(i + BANDE + 1).min(n)).map(|j| base[i * (n + 1) + j] * y[j]).sum::<f64>() - base[i * (n + 1) + n])).sum();
            libre + limites.iter().map(|q| LIMITE * depasse(&y, q).max(0.0) * q.0.iter().map(|(i, a)| a * d[*i]).sum::<f64>()).sum::<f64>()
        };
        let mut pas = 1.0;
        if derivee(1.0) > 0.0 {
            let (mut bas, mut haut) = (0.0, 1.0);
            for _ in 0..30 { let t = (bas + haut) / 2.0; if derivee(t) > 0.0 { haut = t; } else { bas = t; } }
            pas = bas;
        }
        for (z, d) in z.iter_mut().zip(&d) { *z += pas * d; }
        if d.iter().all(|d| d.abs() < 1e-5) { break; }
    }
    z.into_iter().map(|v| v + z0).collect()
}

/// Demi-largeur de bande du système : une équation ne relie que des points à trois rangs au plus.
const BANDE: usize = 3;

/// Système linéaire `n` × `n + 1`, symétrique, défini positif et à bande.
fn resoudre(mut m: Vec<f64>, n: usize) -> Vec<f64> {
    let w = n + 1;
    for c in 0..n {
        let fin = (c + BANDE).min(n - 1);
        for i in c + 1..=fin {
            let f = m[i * w + c] / m[c * w + c];
            if f != 0.0 { for j in (c..=fin).chain([n]) { m[i * w + j] -= f * m[c * w + j]; } }
        }
    }
    let mut z = vec![0.0; n];
    for i in (0..n).rev() {
        z[i] = (m[i * w + n] - (i + 1..=(i + BANDE).min(n - 1)).map(|j| m[i * w + j] * z[j]).sum::<f64>()) / m[i * w + i];
    }
    z
}

impl Norme {
    /// Longueur d'un tronçon que ses deux cercles peuvent occuper : il reste une seconde de pente droite, moins s'il est court.
    fn place(&self, l: f64) -> f64 { (l - self.seconde).max(0.7 * l) }
}

/// Raccordements circulaires au rayon voulu. Il n'est réduit que si des altitudes ou des pentes imposées ne lui laissent pas la place,
/// et grandit pour un faible changement de pente, tant que la place le permet.
fn raccorder(o: &Ossature, z: &[f64], n: &Norme) -> Vec<SommetLong> {
    let pente = |i: usize| (z[i + 1] - z[i]) / (o.s[i + 1] - o.s[i]);
    let m = z.len();
    let mut pl: Vec<SommetLong> = (0..m).map(|i| {
        let dp = if i > 0 && i + 1 < m { pente(i) - pente(i - 1) } else { 0.0 };
        SommetLong { s: o.s[i], z: z[i], r: if dp.abs() > MEME_PENTE { o.rayon(i, dp, n) } else { 0.0 } }
    }).collect();
    // Longueur prise avant et après chaque sommet.
    let prise = |pl: &[SommetLong], i: usize| cercle(pl, i).map_or([0.0; 2], |c| [pl[i].s - c.de, c.a - pl[i].s]);
    let place = |i: usize| n.place(o.s[i + 1] - o.s[i]) + 0.01 * (o.s[i + 1] - o.s[i]);
    let serre: Vec<f64> = (0..m - 1).map(|i| (place(i) / (prise(&pl, i)[1] + prise(&pl, i + 1)[0]).max(1e-9)).min(1.0)).collect();
    for i in 1..m - 1 { pl[i].r *= serre[i - 1].min(serre[i]); }
    for i in 1..m - 1 {
        let q = prise(&pl, i);
        if o.rv[i].is_some() || q[0] <= 0.0 { continue; }
        let libre = [place(i - 1) - prise(&pl, i - 1)[1], place(i) - prise(&pl, i + 1)[0]];
        let r = pl[i].r;
        pl[i].r = rond(r * (n.seconde / (q[0] + q[1])).min(libre[0] / q[0]).min(libre[1] / q[1])).max(r);
    }
    pl
}

/// Rayon arrondi au-dessous : à la dizaine, puis à la centaine à partir de 1 000 m.
fn rond(r: f64) -> f64 { let pas = if r < 1000.0 { 10.0 } else { 100.0 }; (r / pas).floor() * pas }

/// Sous cet écart (m/m), deux pentes n'en font qu'une.
const MEME_PENTE: f64 = 5e-5;

// ---------------------------------------------------------------- profils en travers

struct Coupe { projet: [P; 7], deblai: [bool; 2], /// Talus qui n'atteint pas le terrain.
    ouvert: [bool; 2] }

fn coupe(q: &Profil, (z, p): (f64, f64), g: &Reglages) -> Coupe {
    // Relief difficile : 10 % de pente résultante au plus, sans descendre sous 2,5 % de dévers.
    let max = if g.voie == TypeVoie::Montagne { (0.01 - p * p).max(0.0).sqrt().max(0.025) } else { 1.0 };
    let demi = |cote: Cote| {
        let (sens, i) = if cote == Cote::Gauche { (-1.0, 0) } else { (1.0, 1) };
        let (v, rive, bord) = (q.devers[i].clamp(-max, max), q.rive[i], q.rive[i] + g.accotement);
        let r = P { d: sens * rive, z: z + v * rive };
        let b = P { d: sens * bord, z: r.z + v.min(-0.04) * g.accotement };
        match entree_en_terre(&q.tn, b, cote, q.talus[i][0], q.talus[i][1]) {
            Some(e) => (e.point, b, r, e.deblai, false),
            None => {
                let fin = if cote == Cote::Gauche { q.tn[0] } else { q.tn[q.tn.len() - 1] };
                let deblai = fin.z > b.z;
                let d = if sens * fin.d > bord { fin.d } else { b.d };
                let m = if deblai { q.talus[i][0] } else { -q.talus[i][1] };
                (P { d, z: b.z + m * (d - b.d).abs() }, b, r, deblai, true)
            }
        }
    };
    let (pg, bg, rg, dg, og) = demi(Cote::Gauche);
    let (pd, bd, rd, dd, od) = demi(Cote::Droite);
    Coupe { projet: [pg, bg, rg, P { d: 0.0, z }, rd, bd, pd], deblai: [dg, dd], ouvert: [og, od] }
}

/// Ligne des terrassements : le projet, avec le fond de forme sous toute la plate-forme, accotements compris, comme dans Covadis.
fn arase(c: &Coupe, structure: f64) -> [P; 9] {
    let [pg, bg, rg, a, rd, bd, pd] = c.projet;
    let fond = |p: P, d: f64| P { d: p.d + d, z: p.z - structure };
    [pg, bg, fond(bg, 1e-4), fond(rg, 1e-4), fond(a, 0.0), fond(rd, -1e-4), fond(bd, -1e-4), bd, pd]
}

/// Contours des couches en coupe : dessus de gauche à droite, puis dessous. Les accotements se ferment à côté des couches de la chaussée.
fn nappes(c: &Coupe, g: &Reglages) -> Vec<Nappe> {
    let [_, bg, rg, a, rd, bd, _] = c.projet;
    let mut out = Vec::new();
    let mut haut = 0.0;
    for (i, q) in g.couches.iter().enumerate() {
        let bande = |l: &[P]| l.iter().map(|p| [p.d, p.z - haut]).chain(l.iter().rev().map(|p| [p.d, p.z - haut - q.e])).map(|p| p.map(au_mm)).collect::<Vec<P2>>();
        if q.large { out.push(Nappe { nom: q.nom.clone(), rang: Some(i), contour: bande(&[bg, rg, a, rd, bd]) }); } else {
            out.push(Nappe { nom: q.nom.clone(), rang: Some(i), contour: bande(&[rg, a, rd]) });
            if g.accotement > 0.0 { for l in [[bg, rg], [rd, bd]] { out.push(Nappe { nom: ACCOTEMENTS.into(), rang: None, contour: bande(&l) }); } }
        }
        haut += q.e;
    }
    out
}

/// Quantités des couches, par la moyenne des largeurs de deux profils successifs.
fn metrer(profils: &[Profil], z: &[(f64, f64)], g: &Reglages) -> Vec<Metre> {
    let largeurs: Vec<_> = profils.iter().zip(z).map(|(q, z)| { let c = coupe(q, *z, g).projet; (q.s, c[4].d - c[2].d, c[5].d - c[1].d) }).collect();
    let (chaussee, tout) = largeurs.windows(2).fold((0.0, 0.0), |t, w| { let d = (w[1].0 - w[0].0) / 2.0; (t.0 + (w[0].1 + w[1].1) * d, t.1 + (w[0].2 + w[1].2) * d) });
    let mut out: Vec<_> = g.couches.iter().enumerate().map(|(i, q)| { let surface = if q.large { tout } else { chaussee }; Metre { nom: q.nom.clone(), rang: Some(i), volume: surface * q.e, surface } }).collect();
    let e: f64 = g.couches.iter().filter(|q| !q.large).map(|q| q.e).sum();
    if e > 0.0 && tout - chaussee > 0.01 { out.push(Metre { nom: ACCOTEMENTS.into(), rang: None, volume: (tout - chaussee) * e, surface: tout - chaussee }); }
    out
}

/// Volumes par la moyenne des surfaces de deux profils successifs.
fn volumes(profils: &[Profil], z: &[(f64, f64)], g: &Reglages) -> Volumes {
    let mut v = Volumes::default();
    let mut avant: Option<(f64, Surfaces, f64)> = None;
    for (q, z) in profils.iter().zip(z) {
        let c = coupe(q, *z, g);
        let f = surfaces(&q.decape, &arase(&c, g.epaisseur()));
        let large = c.projet[6].d - c.projet[0].d;
        if let Some((s, a, l)) = avant {
            let d = (q.s - s) / 2.0;
            v.deblai += (a.deblai + f.deblai) * d;
            v.remblai += (a.remblai + f.remblai) * d;
            v.decapage += (l + large) * d * g.decapage;
        }
        avant = Some((q.s, f, large));
    }
    v.solde = v.deblai * g.reemploi - v.remblai;
    v
}

// ---------------------------------------------------------------- projet

/// Au dixième de millimètre : le fruit d'un mur à 1/1000 doit rester lisible.
fn au_dixieme(v: f64) -> f64 { (v * 1e4).round() / 1e4 }

fn au_mm(v: f64) -> f64 { (v * 1e3).round() / 1e3 }

fn au_cm(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

/// `None` : moins de deux sommets distincts.
pub fn etudier(d: &Demande, relief: &Relief) -> Option<(Plan, Option<Etude>)> {
    let g = &d.reglages;
    let norme = g.norme();
    let (axe, raccords) = batir_axe(&d.sommets, g)?;
    let pente_lacet = raccords.iter().find(|r| r.lacet).map(|r| pente_lacet(r, g, &norme));
    let mut plan = Plan { longueur: axe.longueur(), pente_lacet, r_min: norme.r_min, pente_max: norme.pente, arret: norme.arret, saillant: norme.saillant, rentrant: norme.rentrant, coordonne: norme.coordonne, raccords, ..Default::default() };
    let points = abscisses(&axe, &[]);
    plan.axe = points.iter().map(|s| { let q = axe.en(*s); [au_dixieme(q.x), au_dixieme(q.y)] }).collect();
    let rang = |s: f64| points.partition_point(|p| *p < s - 0.06).min(points.len() - 1);
    plan.troncons = axe.elements().iter().map(|e| Troncon { courbe: e.k0 != 0.0 || e.k1 != 0.0, de: rang(e.s), a: rang(e.s + e.l), s0: e.s, s1: e.s + e.l, sens: if e.k0 == 0.0 && e.k1 == 0.0 { 0.0 } else { (e.k0 + e.k1).signum() } }).collect();
    let virages = virages(&axe, &plan.raccords, g);
    let au_droit = |q: P2| axe.projeter(Point { x: q[0], y: q[1] }).0;
    plan.passages = d.passages.iter().map(|q| au_droit([q.x, q.y])).collect();
    plan.sections = d.sections.iter().map(|q| { let (a, b) = (au_droit(q.de), au_droit(q.a)); [a.min(b), a.max(b)] }).collect();
    // La ligne rouge se cale sur des profils réguliers ; les peignes suivent, puisque certains sont à ses points caractéristiques.
    let Some(profils) = lire_profils(&axe, &virages, relief, d, &plan.sections, &plan.passages) else { return Some((plan, None)) };
    plan.relief = true;

    let tenus = tenus(&plan.raccords, &plan.passages, d, &norme, [profils[0].z_tn, profils[profils.len() - 1].z_tn]);
    let essai = |o: &Ossature, h: f64| {
        // Une altitude imposée est celle de la route : le croisement des pentes s'en écarte de la flèche du cercle.
        let mut fleche = vec![0.0; o.s.len()];
        let mut pl = Vec::new();
        for _ in 0..12 {
            pl = raccorder(o, &ligne_rouge(o, &tenus, &profils, h, &norme, &fleche), &norme);
            let suite: Vec<f64> = pl.iter().zip(&o.tenu).map(|(q, m)| if m.is_some_and(|m| tenus[m].z.is_some()) { altitude(&pl, q.s).0 - q.z } else { 0.0 }).collect();
            let ecart = suite.iter().zip(&fleche).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            fleche = suite;
            if ecart < 5e-4 { break; }
        }
        let cotes: Vec<(f64, f64)> = profils.iter().map(|q| altitude(&pl, q.s)).collect();
        let v = volumes(&profils, &cotes, g);
        ((pl, h, fleche), cotes, v)
    };
    let resoudre_long = |c: &Coordination| {
        let mut o = ossature(&tenus, &norme, c.clone());
        let n = o.s.len();
        simplifier(&mut o, &tenus, &profils, 0.0, &norme, vec![0.0; n]);
        let ((pl, ..), _, v) = loop {
            let q = equilibrer(|h| essai(&o, h));
            if !simplifier(&mut o, &tenus, &profils, q.0.1, &norme, q.0.2.clone()) { break q; }
        };
        (o, pl, v)
    };
    let courbes = courbes_en_plan(&axe, &virages);
    let (o, pl) = coordonner(&courbes, &norme, resoudre_long);
    let tabulation = tabuler(&axe, &plan.passages, &sommets_utiles(pl.clone()), &d.tabulation);
    // Au bout d'une section de talus, un profil de part et d'autre : le changement est franc.
    let demandees: Vec<f64> = tabulation.iter().map(|q| q.s).chain(plan.sections.iter().flat_map(|q| [q[0] - 0.05, q[0], q[1], q[1] + 0.05])).collect();
    let Some(profils) = lire_profils(&axe, &virages, relief, d, &plan.sections, &demandees) else { return Some((plan, None)) };
    let cotes: Vec<(f64, f64)> = profils.iter().map(|q| altitude(&pl, q.s)).collect();
    plan.volumes = volumes(&profils, &cotes, g);

    let pente = |i: usize| (pl[i + 1].z - pl[i].z) / (pl[i + 1].s - pl[i].s);
    plan.pentes = (0..pl.len() - 1).map(|i| Pente {
        sommet: if tenus[o.origine[i]].passage.is_some_and(|q| d.passages[q].p.is_some()) { None } else { tenus[o.origine[i]].dernier }, passage: tenus[o.origine[i]].passage, s0: pl[i].s, s1: pl[i + 1].s, p: pente(i),
        impose: tenus[o.origine[i]].p.is_some(), forte: pente(i).abs() > o.max[i] + 1e-3, max: o.max[i],
    }).collect();
    plan.noeuds = pl.iter().zip(&o.tenu).enumerate().map(|(i, (q, m))| { let c = cercle(&pl, i); Noeud {
        s: q.s, z: altitude(&pl, q.s).0, zs: q.z, r: q.r, min: if i > 0 && i + 1 < pl.len() { if pente(i) < pente(i - 1) { norme.saillant } else { norme.rentrant } } else { 0.0 },
        de: c.map_or(q.s, |c| c.de), a: c.map_or(q.s, |c| c.a), sommet: m.and_then(|m| tenus[m].sommet), passage: m.and_then(|m| tenus[m].passage),
    } }).collect();
    plan.reperes = tenus.iter().map(|t| Repere { s: t.s, z: altitude(&pl, t.s).0, sommet: t.sommet, dernier: t.dernier, passage: t.passage }).collect();
    for (i, q) in plan.pentes.iter().enumerate() {
        if let Some(v) = tenus[o.origine[i]].p.filter(|v| (v - q.p).abs() > 5e-4) {
            plan.alertes.push(Alerte { s: (q.s0 + q.s1) / 2.0, texte: format!("Pente de {:.1} % incompatible avec les altitudes imposées", 100.0 * v).replace('.', ",") });
        }
    }
    alerter(&mut plan);
    for q in defauts(&sommets_utiles(pl.clone()), &courbes, &norme) {
        let (s, texte) = match q {
            Defaut::Rayon { i, r, c } => { let q = sommets_utiles(pl.clone())[i]; (q.s, format!("Rayon en long de {:.0} m dans un virage de {:.0} m, {r:.0} m conseillés", q.r, courbes[c].r)) }
            Defaut::PointHaut { s, c, .. } => (s, format!("Point haut qui cache l'entrée du virage de {:.0} m", courbes[c].r)),
        };
        plan.alertes.push(Alerte { s, texte });
    }
    let vues: Vec<_> = profils.iter().zip(&cotes).map(|(q, z)| (q.s, z.0, q.a)).collect();
    plan.alertes.extend(pertes(&vues, &norme).into_iter().map(|s| Alerte { s, texte: "Perte de tracé : la route disparaît puis réapparaît".into() }));

    plan.couches = metrer(&profils, &cotes, g);
    let plan_couches = plan.couches.clone();
    let mut cumul = (0.0, 0.0);
    let mut avant: Option<(f64, Surfaces)> = None;
    let mut suite = tabulation.iter().enumerate().peekable();
    for (q, z) in profils.iter().zip(&cotes) {
        let c = coupe(q, *z, g);
        let f = surfaces(&q.decape, &arase(&c, g.epaisseur()));
        if let Some((s, a)) = avant {
            cumul.0 += (a.deblai + f.deblai) * (q.s - s) / 2.0;
            cumul.1 += (a.remblai + f.remblai) * (q.s - s) / 2.0;
        }
        avant = Some((q.s, f));
        let hauteurs = [(c.projet[0].z - c.projet[1].z).abs(), (c.projet[6].z - c.projet[5].z).abs()];
        while let Some((i, p)) = suite.next_if(|(_, p)| p.s < q.s + 0.02) {
            plan.tabulation.push(Tabule {
                n: d.tabulation.premier + i as u32, s: p.s, passage: p.passage, nature: p.nature.clone(), tn: q.z_tn, z: z.0, pente: z.1,
                deblai: f.deblai, remblai: f.remblai, cumul_deblai: cumul.0, cumul_remblai: cumul.1, hauteurs,
            });
        }
        let mur = [0, 1].map(|i| q.talus[i][usize::from(!c.deblai[i])] >= PENTE_MUR && hauteurs[i] > 0.05);
        batir_murs(&mut plan.murs, q, &c, d, hauteurs, mur, plan.stations.len());
        let (sin, cos) = q.a.sin_cos();
        plan.stations.push(Station {
            s: q.s, tn: q.z_tn, z: z.0, deblai: c.deblai, ouvert: c.ouvert, mur, section: [0, 1].map(|i| q.section[i][usize::from(!c.deblai[i])]), sections: q.section,
            q: c.projet.map(|p| [au_dixieme(q.x + p.d * sin), au_dixieme(q.y - p.d * cos), au_dixieme(p.z)]),
        });
        // Une alerte par talus ouvert, au premier profil concerné.
        for (i, nom) in ["gauche", "droit"].iter().enumerate() {
            let texte = if q.borne[i] { "Soutènement à prévoir entre deux branches".into() } else { format!("Talus {nom} sans entrée en terre") };
            let proche = plan.alertes.iter().any(|a| a.texte == texte && q.s - a.s < 100.0);
            if c.ouvert[i] && !proche { plan.alertes.push(Alerte { s: q.s, texte }); }
        }
    }
    plan.alertes.sort_by(|a, b| a.s.total_cmp(&b.s));
    courbes_projet(&mut plan, d.equidistance, d.maitresse);
    let (stations, tabulation, volumes) = (plan.stations.clone(), plan.tabulation.clone(), plan.volumes);
    Some((plan, Some(Etude { profils, z: cotes, reglages: g.clone(), sections: d.sections.clone(), volumes, couches: plan_couches, long: sommets_utiles(pl), axe, stations, tabulation })))
}

/// Ligne rouge sans les sommets où la pente ne change pas.
fn sommets_utiles(pl: Vec<SommetLong>) -> Vec<SommetLong> {
    let fin = pl.len() - 1;
    pl.into_iter().enumerate().filter(|(i, q)| *i == 0 || *i == fin || q.r > 0.0).map(|(_, q)| q).collect()
}

/// Prolonge les murs jusqu'au profil `q`, ou en commence. Chacun s'arrête où cesse l'ouvrage.
fn batir_murs(murs: &mut Vec<Mur>, q: &Profil, c: &Coupe, d: &Demande, hauteurs: [f64; 2], mur: [bool; 2], rang: usize) {
    for i in [0, 1] {
        if !mur[i] { continue; }
        let g = &d.reglages;
        let n = usize::from(!c.deblai[i]);
        let nom = q.section[i][n].and_then(|k| d.sections[k].talus(n)).map_or([&g.nom_deblai, &g.nom_remblai][n], |t| &t.nom).clone().unwrap_or_else(|| "Mur".into());
        match murs.iter_mut().rev().find(|m| m.droite == (i == 1)) {
            Some(m) if m.nom == nom && m.rang + 1 == rang => {
                m.surface += (m.derniere + hauteurs[i]) / 2.0 * (q.s - m.s1);
                (m.s1, m.derniere, m.hauteur, m.rang) = (q.s, hauteurs[i], m.hauteur.max(hauteurs[i]), rang);
            }
            _ => murs.push(Mur { nom, droite: i == 1, s0: q.s, s1: q.s, hauteur: hauteurs[i], surface: 0.0, derniere: hauteurs[i], rang }),
        }
    }
}

/// Cherche un profil en long d'accord avec les virages, sans plus que doubler les terrassements. Ce qui reste est signalé.
fn coordonner(courbes: &[Courbe], n: &Norme, resoudre_long: impl Fn(&Coordination) -> (Ossature, Vec<SommetLong>, Volumes)) -> (Ossature, Vec<SommetLong>) {
    let mut c = Coordination { virages: courbes.to_vec(), ..Default::default() };
    let mut q = resoudre_long(&c);
    if !n.coordonne { return (q.0, q.1); }
    let terres = |v: &Volumes| v.deblai + v.remblai;
    let plafond = 2.0 * terres(&q.2) + 200.0;
    let (mut vus, mut refuses, mut groupe): (Vec<f64>, Vec<f64>, bool) = (Vec::new(), Vec::new(), true);
    for _ in 0..12 {
        let d = defauts(&q.1, courbes, n);
        // Tous les rayons à la fois, puis un par un si l'ensemble est refusé ; jamais ceux qui sont saisis.
        let mut essai = c.clone();
        for x in &d { if let Defaut::Rayon { i, r, .. } = x { let s = q.1[*i].s; if q.0.rv[*i].is_none() && (groupe || essai.rayons.len() == c.rayons.len()) && !refuses.iter().any(|y| (y - s).abs() < 0.5) && !c.rayons.iter().any(|y| (y.0 - s).abs() < 0.5 && y.1 >= *r) { essai.rayons.push((s, *r)); } } }
        let rayons = essai.rayons[c.rayons.len()..].to_vec();
        let mut essais = Vec::new();
        if essai.rayons.len() > c.rayons.len() { essais.push(essai); } else {
            let Some(zone) = d.iter().find_map(|x| match x { Defaut::PointHaut { zone, .. } if !vus.contains(&zone[0]) => Some(*zone), _ => None }) else { break };
            vus.push(zone[0]);
            // Le point haut passe après la zone si la route y monte, avant si elle y descend.
            let marge = 0.03 * n.saillant;
            // Un peu au-delà : sur un cercle, le point haut est plus près de la pente faible.
            for (sens, zone, x) in [(1.0, [zone[0], zone[1] + marge], zone[1] + marge), (-1.0, [zone[0] - marge, zone[1]], zone[0] - marge)] { let mut e = c.clone(); e.sens.push((zone, sens, x)); essais.push(e); }
        }
        let suite = essais.into_iter().map(|e| { let r = resoudre_long(&e); (e, r) }).filter(|(_, r)| terres(&r.2) <= plafond)
            .map(|(e, r)| (defauts(&r.1, courbes, n).len(), e, r)).min_by(|a, b| a.0.cmp(&b.0).then(terres(&a.2 .2).total_cmp(&terres(&b.2 .2))));
        match suite { Some((k, e, r)) if k < d.len() || e.rayons.len() > c.rayons.len() && k <= d.len() => { (c, q) = (e, r); } _ => if rayons.len() == 1 { refuses.push(rayons[0].0); } else if rayons.len() > 1 { groupe = false; } }
    }
    (q.0, q.1)
}

/// Relève ou abaisse la ligne rouge jusqu'à ce que les déblais réutilisables couvrent les remblais.
fn equilibrer<A, B>(essai: impl Fn(f64) -> (A, B, Volumes)) -> (A, B, Volumes) {
    let libre = essai(0.0);
    let atteint = |v: &Volumes| v.solde.abs() <= (0.003 * (v.deblai + v.remblai)).max(0.5);
    if atteint(&libre.2) { return libre; }
    // Encadrement dans le sens utile, puis fausse position (Illinois).
    let sens = libre.2.solde.signum();
    let (mut a, mut fa) = (0.0, libre.2.solde);
    let Some((mut b, mut fb)) = [0.5, 1.5, 4.0, 10.0].iter().find_map(|h| {
        let f = essai(sens * h).2.solde;
        if f * sens <= 0.0 { Some((sens * h, f)) } else { (a, fa) = (sens * h, f); None }
    }) else { return libre };
    let mut dernier = libre;
    for _ in 0..30 {
        let h = b - fb * (b - a) / (fb - fa);
        dernier = essai(h);
        if atteint(&dernier.2) { break; }
        let f = dernier.2.solde;
        if f * fb < 0.0 { (a, fa) = (b, fb); } else { fa /= 2.0; }
        (b, fb) = (h, f);
    }
    dernier
}

fn alerter(plan: &mut Plan) {
    let virgule = |t: String| t.replace('.', ",");
    let mut a = std::mem::take(&mut plan.alertes);
    for (_, r) in plan.raccords.iter().enumerate().filter(|(i, r)| r.meneur == *i) {
        if r.serre { a.push(Alerte { s: r.s, texte: "Lacet trop fermé, ses branches se chevauchent".into() }); }
        else if r.reduit { a.push(Alerte { s: r.s, texte: format!("Rayon ramené à {:.0} m, faute de place", r.r) }); }
    }
    for p in &plan.pentes {
        let s = (p.s0 + p.s1) / 2.0;
        if p.forte { a.push(Alerte { s, texte: virgule(format!("Pente de {:.1} %, maximum {:.1} %", 100.0 * p.p.abs(), 100.0 * p.max)) }); }
    }
    for i in 1..plan.noeuds.len() - 1 {
        let (q, dp) = (&plan.noeuds[i], plan.pentes[i].p - plan.pentes[i - 1].p);
        let (nom, min) = (if dp < 0.0 { "saillant" } else { "rentrant" }, q.min);
        if dp.abs() > 5e-3 && q.r < 0.99 * min { a.push(Alerte { s: q.s, texte: format!("Rayon {nom} de {:.0} m, minimum {min:.0} m", q.r) }); }
    }
    plan.alertes = a;
}

/// Courbes de niveau de la surface projet, exactes sur les triangles tendus entre deux profils.
fn courbes_projet(plan: &mut Plan, eq: f64, maitresse: f64) {
    if eq <= 0.0 { return; }
    let (mut fines, mut maitresses, mut talus) = (Vec::new(), Vec::new(), Vec::new());
    let mut couper = |t: [[f64; 3]; 3], en_talus: bool| {
        let (bas, haut) = t.iter().fold((f64::MAX, f64::MIN), |(m, n), p| (m.min(p[2]), n.max(p[2])));
        for n in (bas / eq).floor() as i64 + 1..=(haut / eq).floor() as i64 {
            let h = n as f64 * eq;
            let mut pts = Vec::with_capacity(2);
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                if (a[2] >= h) != (b[2] >= h) {
                    let u = (h - a[2]) / (b[2] - a[2]);
                    pts.push([a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])]);
                }
            }
            if let [a, b] = pts[..] {
                let l = if (h / maitresse).fract() == 0.0 { &mut maitresses } else if en_talus { &mut talus } else { &mut fines };
                l.extend([a[0], a[1], b[0], b[1]].map(au_cm));
            }
        }
    };
    for w in plan.stations.windows(2) {
        for j in 0..6 {
            let [a, b, c, d] = [w[0].q[j], w[0].q[j + 1], w[1].q[j + 1], w[1].q[j]];
            couper([a, b, c], j % 5 == 0);
            couper([a, c, d], j % 5 == 0);
        }
    }
    (plan.fines, plan.maitresses, plan.fines_talus) = (fines, maitresses, talus);
}

impl Etude {
    /// Profil en travers le plus proche d'une abscisse, dans le sens de la marche.
    pub fn travers(&self, s: f64) -> Travers {
        let i = (0..self.profils.len()).min_by(|a, b| (self.profils[*a].s - s).abs().total_cmp(&(self.profils[*b].s - s).abs())).unwrap_or(0);
        let q = &self.profils[i];
        let c = coupe(q, self.z[i], &self.reglages);
        let a = arase(&c, self.reglages.epaisseur());
        let f = surfaces(&q.decape, &a);
        let paires = |l: &[P]| l.iter().map(|p| [au_mm(p.d), au_mm(p.z)]).collect::<Vec<P2>>();
        let (d0, d1) = (c.projet[0].d - 5.0, c.projet[6].d + 5.0);
        let tn: Vec<P> = q.tn.iter().copied().filter(|p| p.d >= d0 && p.d <= d1).collect();
        Travers { s: q.s, z: self.z[i].0, tn: paires(&tn), projet: paires(&c.projet), arase: paires(&a), couches: nappes(&c, &self.reglages), deblai: f.deblai, remblai: f.remblai }
    }

    /// Courbure et abscisse des profils, pour les essais.
    pub fn abscisses(&self) -> Vec<(f64, f64)> { self.profils.iter().map(|q| (q.s, q.k)).collect() }
}
