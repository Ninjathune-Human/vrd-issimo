# VRD-ISSIMO

![VRD-ISSIMO](docs/banniere.png)

**[Ouvrir l'application · Open the app](https://ninjathune-human.github.io/vrd-issimo/)**

## Français

**Pitch.** On trace l'axe d'une voie sur la carte ; la route, ses talus et ses courbes de niveau se modèlent aussitôt sur le relief, déblais et remblais équilibrés.

**Principes.**
- Fond IGN : photo, plan ou ombrage LiDAR HD, cadastre, altitudes LiDAR HD ou, à défaut, RGE ALTI.
- L'axe est un polygone : chaque sommet porte un rayon, une clothoïde et une altitude, chaque alignement une pente. Ce qui n'est pas saisi est calculé.
- Aucun rayon sous le minimum du type de voie : un angle fermé devient un lacet, un sommet tiré s'arrête à la limite. Les courbes sont élargies côté intérieur.
- La ligne rouge suit le terrain sous la pente maximale, puis se cale en hauteur jusqu'à l'équilibre des terres. Les pentes et altitudes imposées sont tenues.
- Profils en long et en travers, volumes, points à revoir (rayons, pentes, talus sans entrée en terre).
- Valeurs R1, R2 et relief difficile : ARP 2022 (Cerema). Desserte : valeurs usuelles, girations d'une voie engins (11 m à l'intérieur, S = 15 / R).
- Moteur Rust compilé en WebAssembly, un seul fichier `index.html`, PC, iPad et iPhone. Le projet reste dans le navigateur.

Outil d'esquisse : les volumes dépendent du relief de l'IGN et ne remplacent ni un levé ni une étude géotechnique.

**Compiler.** `./build.sh` (Rust avec la cible `wasm32-unknown-unknown`, Python 3), puis ouvrir `dist/index.html`.

**Licence.** [MIT](LICENSE). Dépendances `serde` et `serde_json` sous MIT ou Apache-2.0. Données © IGN, selon ses conditions.

## English

**Pitch.** Draw a road axis on the map; the road, its side slopes and the contour lines are modelled on the terrain at once, with cut and fill balanced.

**Principles.**
- IGN basemap (France): aerial photo, plan or LiDAR HD hillshade, cadastre, elevations from LiDAR HD or, failing that, RGE ALTI.
- The axis is a polygon: each vertex carries a radius, a clothoid and an elevation, each side a gradient. Anything left blank is computed.
- No radius below the minimum for the road type: a sharp angle becomes a hairpin loop, a dragged vertex stops at the limit. Curves are widened on the inside.
- The vertical profile follows the terrain within the maximum gradient, then shifts in height until earthworks balance. Imposed gradients and elevations are kept.
- Long and cross sections, volumes, points to review (radii, gradients, slopes that never meet the ground).
- R1, R2 and difficult terrain values: ARP 2022 (Cerema). Access roads: common practice, with French fire-engine turning rules (11 m inner radius, S = 15 / R).
- Rust engine compiled to WebAssembly, a single `index.html`, for PC, iPad and iPhone. Projects stay in the browser.

A sketching tool: volumes depend on IGN elevation data and replace neither a survey nor a geotechnical study.

**Build.** `./build.sh` (Rust with the `wasm32-unknown-unknown` target, Python 3), then open `dist/index.html`.

**Licence.** [MIT](LICENSE). Dependencies `serde` and `serde_json` under MIT or Apache-2.0. Data © IGN, under its terms.
