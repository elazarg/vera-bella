#!/usr/bin/env python3
"""La Haye Sainte 1815 (docs/58 §1): the map frame from the dossier's points (docs/43 §16.3).

Flat-earth from 50.6741 N, 4.4090 E: x = (lon - 4.4090) * 70,550 m, y = (lat - 50.6741) * 111,200 m
(metres per degree at 50.678 N). Prints each point of the dossier's table in map metres, which is
how the scenario's coordinates were put. No ground data is fetched: the 1815 relief near the farm
is not today's (the Butte du Lion's earth was cut from the ridge, the chaussée widened; docs/58 §1).
Run: python3 -I tools/gen/1815-la-haye-sainte/frame.py
"""
import math

LAT0, LON0 = 50.6741, 4.4090
M_LAT = 111_200.0
M_LON = 111_320.0 * math.cos(math.radians(50.678))

POINTS = [  # (name, lat, lon, how fixed: docs/43 §16.3)
    ("farm quadrangle SW corner", 50.67770, 4.41155, "OSM way 105616615 bbox"),
    ("farm quadrangle NE corner", 50.67828, 4.41226, "OSM way 105616615 bbox"),
    ("barn west door", 50.67772, 4.41160, "estimated"),
    ("road wall south end", 50.67772, 4.4122, "OSM way 105616622"),
    ("road wall north end", 50.67873, 4.4122, "OSM way 105616622"),
    ("orchard SW (1815)", 50.6757, 4.4112, "estimated: 240 x 80 yd"),
    ("orchard NE (1815)", 50.6777, 4.4122, "estimated"),
    ("kitchen-garden north", 50.6787, 4.4119, "estimated"),
    ("abatis", 50.6777, 4.4123, "estimated"),
    ("sandpit (95th)", 50.6791, 4.4128, "estimated"),
    ("crossroads, Ohain road", 50.68041, 4.41198, "OSM ways 513113841 / 35428814"),
    ("La Belle Alliance", 50.66848, 4.41352, "OSM way 425515585"),
]

if __name__ == "__main__":
    print(f"# m per degree: lat {M_LAT:.0f}, lon {M_LON:.0f}")
    for name, lat, lon, how in POINTS:
        x, y = (lon - LON0) * M_LON, (lat - LAT0) * M_LAT
        print(f"{name:28s} x {x:7.1f}  y {y:7.1f}   ({how})")
