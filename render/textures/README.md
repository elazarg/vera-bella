# Tank exterior material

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
