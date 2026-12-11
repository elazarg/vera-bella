# Tank exterior material

`armour-512.png` and `armour-1024.png` use the CC0 [Rusty Metal 02](https://polyhaven.com/a/rusty_metal_02)
material from Poly Haven. RGB stores grayscale diffuse, roughness and displacement, in that order.
The viewer colours the steel with each tank's paint and derives surface normals from the displacement channel.

In the viewer, **? → Tank detail** selects Low, Balanced or High. A link can set the initial
selection with `?tanks=low`, `?tanks=balanced` or `?tanks=high`. Balanced uses the 512 px map
and switches to the close mesh at an 88 CSS px hull length. High uses 1024 px and switches at
48 CSS px. Low uses the simpler mesh at every zoom. The texture and close meshes load on demand.
