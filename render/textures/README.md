# Viewer materials

## Aerial surfaces, plants and sky

The aerial camera uses local texture files. Their appearance is illustrative.
Elevation, movement, visibility and cover come from the simulation. A failed
image load leaves the procedural rendering available.

Two modern rural samples provide variations in meadow colour and crop rows.
Both come from [IGN France, BD ORTHO®](https://www.data.gouv.fr/datasets/bd-ortho-r),
[Open Licence 2.0](https://www.etalab.gouv.fr/wp-content/uploads/2018/11/open-licence.pdf).
The catalogue metadata was updated on 21 December 2026. The extracts were
retrieved on 30 December 2026. Each covers approximately 146 m of ground.
The viewer blends the two extracts into the ground material at different scales.
They do not establish the historical appearance of a particular field.

| Local file | Source image |
| --- | --- |
| `meadow.webp` | [Pasture, 768 × 768](https://data.geopf.fr/wms-r/wms?SERVICE=WMS&VERSION=1.3.0&REQUEST=GetMap&LAYERS=ORTHOIMAGERY.ORTHOPHOTOS&STYLES=&CRS=EPSG%3A3857&BBOX=-40655.054%2C6271404.148%2C-40432.601%2C6271626.601&WIDTH=768&HEIGHT=768&FORMAT=image%2Fjpeg) |
| `crop.webp` | [Crop, 768 × 768](https://data.geopf.fr/wms-r/wms?SERVICE=WMS&VERSION=1.3.0&REQUEST=GetMap&LAYERS=ORTHOIMAGERY.ORTHOPHOTOS&STYLES=&CRS=EPSG%3A3857&BBOX=-40218.481%2C6271937.433%2C-39996.014%2C6272159.9&WIDTH=768&HEIGHT=768&FORMAT=image%2Fjpeg) |

Other materials come from [Poly Haven](https://polyhaven.com/license) under CC0.
The ground and bark files use 768 × 768 WebP diffuse and OpenGL normal
maps. The plants use 1024 × 1024 colour and opacity maps. The sky uses a
4096 × 1024 crop of the upper hemisphere. The viewer bundles all files
in standalone exports.

| Creators | Source assets |
| --- | --- |
| Charlotte Baglioni | [Leafy grass](https://polyhaven.com/a/leafy_grass), [grass ground](https://polyhaven.com/a/grass_ground), [sandy gravel](https://polyhaven.com/a/sandy_gravel) |
| Rob Tuytel | [Brown mud](https://polyhaven.com/a/brown_mud), [brown bark](https://polyhaven.com/a/bark_brown_02), [aerial grass and rock](https://polyhaven.com/a/aerial_grass_rock), [dirt aerial](https://polyhaven.com/a/dirt_aerial_03), [aerial ground rock](https://polyhaven.com/a/aerial_ground_rock), [snow field](https://polyhaven.com/a/snow_field_aerial) |
| Rob Tuytel and Rico Cilliers | [Forest ground](https://polyhaven.com/a/forest_ground_04), [medium grass](https://polyhaven.com/a/grass_medium_01) |
| Rico Cilliers | [Shrub](https://polyhaven.com/a/shrub_01) |
| Amal Kumar | [Gravel road](https://polyhaven.com/a/gravel_road) |
| Greg Zaal and Jarod Guest | [Kloofendal sky](https://polyhaven.com/a/kloofendal_48d_partly_cloudy_puresky) |

### Desert surface

`desert-sediment.webp` is a 1254 × 1254 illustrative colour texture created
for the viewer with the built-in OpenAI image generation tool. Its sediment
marks are decorative. The scenario supplies terrain height and water coverage.

<details><summary>Image generation prompt</summary>

```text
Use case: photorealistic-natural
Asset type: one high-resolution square overhead albedo texture for a 3D terrain renderer.
A crisp, authentic natural-colour orthophotograph, camera pointing vertically down at 90 degrees, of a broad completely flat, uninhabited desert plain typical of the pale gravel desert of northern Sinai. The frame covers approximately 1.6 by 1.6 kilometres, edge to edge. Very finely resolved dry braided runoff marks, tiny interconnecting branching filigree of pale wadi silt stains, ragged patches of darker brown desert pavement and pale dusty cream sand, narrow wispy wind-drift streaks, delicate mineral staining. Irregular distribution at different scales, with a few calmer expanses of smooth sand between more detailed areas. Natural geology, modest contrast, sharply resolved small details. Neutral bright midday diffuse light, no cast shadows. Orthographic, evenly exposed everywhere, no light falloff or directional shading. Square, seamless repeatable borders with continuous ground detail, no focal point.
Ground only. No objects, people, vegetation, roads, tracks, trails, walls, trenches, settlements, agriculture, water, rivers, buildings, vehicles, dunes, craters, mountains, cliffs, large ravines or other landmarks. No horizon, sky, clouds, haze, text, labels, grids, map symbols, vignette, filters, frame, or watermark. Avoid billowy clouds, noisy uniform speckle, marbling and repetitive patterns.
```

</details>

## Tank exterior material

`armour-512.png` and `armour-1024.png` use the CC0 [Rusty Metal 02](https://polyhaven.com/a/rusty_metal_02)
material from Poly Haven. RGB stores grayscale diffuse, roughness and displacement, in that order.
The viewer colours the steel with each tank's paint and derives surface normals from the displacement channel.

The material is available for the Sherman, Panzer IV, Panther, StuG III, Centurion, T-55 and T-62.
WWII vehicles share wheels and tracks by configuration while keeping individual hull fittings and markings.

In the viewer, **? → Tank detail** selects Low, Balanced or High. A link can set the initial
selection with `?tanks=low`, `?tanks=balanced` or `?tanks=high`. Balanced uses the 512 px map
and switches to the close mesh at an 88 CSS px hull length. High uses 1024 px and switches at
48 CSS px. At 144 CSS px, High adds exterior fittings, turret contact shading, and a separate
finish for paint, steel, rubber and glass. Low uses the simpler running gear at every zoom.
The texture and close meshes load on demand.
