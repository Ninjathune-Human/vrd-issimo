# VRD-ISSIMO

![VRD-ISSIMO](docs/banniere.png)

**[Ouvrir l'application · Open the app](https://ninjathune-human.github.io/vrd-issimo/)**

## Français

**Pitch.** On trace l'axe d'une voie sur la carte ; la route, ses talus et ses courbes de niveau se modèlent aussitôt sur le relief, déblais et remblais équilibrés.

**Principes.**
- Fond IGN : photo, plan ou ombrage LiDAR HD, cadastre, altitudes LiDAR HD ou, à défaut, RGE ALTI.
- L'axe est un polygone : chaque sommet porte un rayon, une clothoïde et une altitude, chaque alignement une pente. Ce qui n'est pas saisi est calculé.
- Aucun rayon sous le minimum du type de voie : un angle fermé ou deux points rapprochés deviennent un lacet, et tout point est accepté. Les courbes sont élargies côté intérieur.
- La ligne rouge suit le terrain sous la pente maximale, puis se cale en hauteur jusqu'à l'équilibre des terres. Les pentes et altitudes imposées sont tenues.
- Peignes : un profil à chaque point caractéristique du plan et du profil en long, puis tous les X m entre eux ; cotes des deux bords de chaussée sur chaque profil en plan ; tableau des cotes, pentes, surfaces et cumuls.
- Axe en plan et ligne rouge alternent toujours une droite et une courbe tangentes, comme Covadis l'attend.
- Calcul en Lambert-93. Export pour Covadis et AutoCAD : LandXML (axe, courbe projet, surfaces), DXF du plan 3D, du profil en long et des profils types, fiche de reconstruction.
- La vitesse de circulation donne la distance d'arrêt, donc les rayons des cercles qui raccordent les pentes : saillant pour voir un obstacle de 0,50 m, rentrant pour le confort. Les pentes se choisissent pour leur laisser la place.
- Coordination du plan et du profil en long (ARP 2022) : rayon en long d'au moins 6 fois celui du virage, points hauts éloignés des entrées de virage, pertes de tracé signalées. Automatique hors desserte et chemin étroit.
- Une pente bloquée ne bouge plus quand le reste se rééquilibre.
- Talus choisis en touchant leur polyligne, à gauche ou à droite, d'un bout à l'autre du déblai ou du remblai. Terre armée, berlinoise, paroi clouée et murs ont un fruit de 1/1000, car Covadis ne lit pas les faces verticales.
- Couches de chaussée : matériau, épaisseur et largeur de chacune, dessinées en coupe, avec leurs volumes ; accotements métrés à part.
- Profils en long et en travers, volumes, surfaces de murs, points à revoir (rayons, pentes, talus sans entrée en terre).
- Vue 3D : terrain relevé, déblais, remblais et chaussée, bâtiments de la BD TOPO, en rouge ceux que le projet touche.
- Relief difficile (ARP 2022, chapitre 6) : largeurs selon les fonctions, 10 % ou 8 % de pente, lacets à 6,50 m de rayon intérieur sur 8 m de chaussée, clothoïdes facultatives. Pente et rayon limites se modifient.
- Valeurs R1 et R2 : ARP 2022 (Cerema). Desserte : valeurs usuelles, girations d'une voie engins (11 m à l'intérieur, S = 15 / R). Chemin étroit : 4 m de chaussée, 6 m de rayon à l'axe, 16 % de pente.
- Moteur Rust compilé en WebAssembly, un seul fichier `index.html`, PC, iPad et iPhone. Le projet reste dans le navigateur.

Outil d'esquisse : les volumes dépendent du relief de l'IGN et ne remplacent ni un levé ni une étude géotechnique.

**Compiler.** `./build.sh` (Rust avec la cible `wasm32-unknown-unknown`, Python 3), puis ouvrir `dist/index.html`.

**Licence.** [MIT](LICENSE). Dépendances `serde` et `serde_json` sous MIT ou Apache-2.0, `three.js` sous MIT. Données © IGN, selon ses conditions.

## English

**Pitch.** Draw a road axis on the map; the road, its side slopes and the contour lines are modelled on the terrain at once, with cut and fill balanced.

**Principles.**
- IGN basemap (France): aerial photo, plan or LiDAR HD hillshade, cadastre, elevations from LiDAR HD or, failing that, RGE ALTI.
- The axis is a polygon: each vertex carries a radius, a clothoid and an elevation, each side a gradient. Anything left blank is computed.
- No radius below the minimum for the road type: a sharp angle or two close points become a hairpin loop, and any point is accepted. Curves are widened on the inside.
- The vertical profile follows the terrain within the maximum gradient, then shifts in height until earthworks balance. Imposed gradients and elevations are kept.
- Sections at every characteristic point of the alignment and of the long profile, then every X m in between; levels of both roadway edges on each section in plan; table of levels, gradients, areas and running totals.
- Horizontal alignment and vertical profile always alternate one straight and one tangent curve, as Covadis expects.
- Computed in Lambert-93. Export for Covadis and AutoCAD: LandXML (alignment, design profile, surfaces), DXF of the 3D plan, long section and typical sections, rebuild sheet.
- The design speed sets the stopping distance, hence the radii of the circles joining the gradients: crests for sight of a 0.50 m obstacle, sags for comfort. Gradients are chosen so the circles fit.
- A locked gradient stays put while the rest rebalances.
- Side slopes picked by their polyline, left or right, over the whole cut or fill. Reinforced earth, soldier pile, soil-nailed and plain walls use a 1/1000 batter, since Covadis cannot read vertical faces.
- Horizontal and vertical alignment coordination (ARP 2022): vertical radius at least 6 times the bend radius, crests kept away from bend entries, loss of sight of the road reported.
- Pavement layers: material, thickness and width of each, drawn in cross-section, with volumes; shoulders measured separately.
- Long and cross sections, volumes, wall areas, points to review (radii, gradients, slopes that never meet the ground).
- 3D view: surveyed terrain, cut, fill and roadway, BD TOPO buildings, in red those the project hits.
- Difficult terrain (ARP 2022, chapter 6): widths by road function, 10% or 8% gradient, hairpins with a 6.5 m inner radius on an 8 m roadway, optional clothoids. Gradient and radius limits can be changed.
- R1 and R2 values: ARP 2022 (Cerema). Access roads: common practice, with French fire-engine turning rules (11 m inner radius, S = 15 / R).
- Rust engine compiled to WebAssembly, a single `index.html`, for PC, iPad and iPhone. Projects stay in the browser.

A sketching tool: volumes depend on IGN elevation data and replace neither a survey nor a geotechnical study.

**Build.** `./build.sh` (Rust with the `wasm32-unknown-unknown` target, Python 3), then open `dist/index.html`.

**Licence.** [MIT](LICENSE). Dependencies `serde` and `serde_json` under MIT or Apache-2.0, `three.js` under MIT. Data © IGN, under its terms.
