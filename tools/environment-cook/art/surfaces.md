# Autumn bark and architectural finishes

The two original square studies came from the imagegen tool for this project. Each image is 1,254 × 1,254 pixels with four material samples. [Bark](bark-study.png) contains maple, cedar, poplar and birch. [Wall finishes](wall-study.png) contains clay, exposed aggregate, peeling paint and galvanized steel.

The [material cooker](../src/surfaces.rs) crops the quadrants, overlaps opposite edges, filters across the joins and adds procedural grain and fine pores at the output resolution. The 2,048-pixel materials combine those source patches with generated detail. The images are synthetic and the height field is estimated from pigment and texture frequencies. Relief and surface roughness are artist-defined approximations.

| Array index | Layer | Use |
| ---: | --- | --- |
| 24 | CollegeMaple | Maple, forked broadleaf trunks and fallen timber |
| 25 | RidgeCedar | Conifers, cypresses and fibrous palm stems |
| 26 | MillPoplar | Poplar, willow and the second deciduous trunk group |
| 27 | PaperBirch | Birch stems and their feet |
| 28 | FiredClay | Surface grain over the existing masonry courses |
| 29 | ExposedAggregate | Stone, cast concrete, render and mineral roofs |
| 30 | FlakedEnamel | Weathered painted wood and shop trim |
| 31 | DockGalvanizing | Industrial cladding, metallic panels and supports |

The artwork is compiled locally. The surface extension needs no external downloads. With the earlier environment and facade libraries installed, run `./tools/install-environment.ps1 -SurfacesOnly` in PowerShell 7 from the workspace root. The installer checks all eighteen texture files before enabling these layers. The shader reads height from blue in the last map of this extension and keeps the underlying metalness. Earlier layers retain their original channel meanings.

## Generation instructions

### Bark

Create a square high-resolution 2048 x 2048 game material texture atlas, photoreal macro bark scans, four equal square quadrants exactly 2x2. Perfect butt joins precisely at 50% and 50%, absolutely NO dividing lines or gaps, labels or frames. Each quarter shows a different tree bark albedo. Straight-on flattened ORTHOGRAPHIC unwrapped trunk surface sample about one metre by one metre, no curvature, vertical grain in all quarters. Fill each quarter to the edge with crisp highly detailed tree bark texture, each quarter individually seamless tiling, natural random variation and densely resolved small scale skin, crevices, flakes. Match neutral diffuse softbox illumination across the whole sheet, no directional shadows, no ambient surroundings, no vignetting, no perspective, no trunks seen from a distance. Neutral midtone average exposure, physically plausible saturation. Top-left: mature sugar maple, irregular vertically cracked interlocking rugged scales, warm grey with umber recesses and a few flecks of pale sage lichen. Top-right: weathered chestnut brown cedar bark long stringy vertically flowing fine split fibrous grain with chestnut inner fibers and dark fissures. Bottom-left: gray brown poplar bark with irregular subtle raised diamond fissures, cooler light silver ash raised ridges, restricted tiny pale yellow moss flecks, no thick moss. Bottom-right: silvery paper birch, horizontal dark little lenticels, ivory dry paper thin curling strips with occasional tan exposed patches. Each quadrant must be filled with a SINGLE material. Natural dirt in cavities, realistic field survey scanned PBR albedo quality for a 2005 New England autumn city. No text or UI of any kind.

### Wall materials

Produce a high-resolution 2048x2048 square 2 by 2 texture atlas of FOUR independent authentic photoreal seamless architectural materials albedo scans. Exactly equal quadrants, meet precisely at 50% and 50% with completely invisible joins, no lines or gaps between the four samples, no frames, no text. Each quarter shows straight-on orthographic flattened full bleed surface as if from a professional game photogrammetry library. Soft even diffuse photographic lighting, uniform exposure, no directional cast shadows, no perspective, no bottom edge. Subtle environmental age, circa 2005 New England mill town, crisp granular scanned details, never painterly. Top left an uninterrupted field of single fired clay brick material (only one solid continuous porous terracotta surface, no mortar lines, no bricks laid out) with authentic grain, tiny dark pitted inclusions, sintered browning, chalky burnt orange weathering. Top right: one unbroken surface of aged warm grey raw poured concrete, small holes, grains of fine aggregate, slight variegated rain stains and hairline fractures. Bottom left: one continuous expanse of old pale light putty painted timber with fine linear horizontal wood fibres, distressed cracks flaking through white paint and tiny patches of raw brown grain visible under chips, no plank lines. Bottom right: one uninterrupted surface of weathered dull galvanized steel very fine faceted zinc grain, rain oxidation streaks and a little dark cinnamon coloured rust flecking and pitting, predominantly steel grey. Every sample represents the surface material of a roughly 1 metre square slab and tiles in both directions. NO mortar, seams, objects, bolts, planks, windows, lettering, artifacts, logos, or dividing lines. Each quadrant a completely full-bleed uninterrupted material field.
