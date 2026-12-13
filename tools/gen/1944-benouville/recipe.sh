#!/bin/sh
# Fetch the ground of the Bénouville canal bridge again and rewrite the scenario (docs/51 §2).
# Downloads (OSM API, SRTM tile) go to their own empty directory; they are untrusted and read only
# by the tools with python3 -I. The elevation cut is made but not used by the scenario (docs/51 §2).
set -e
W=${W:-$HOME/.cache/rb-agents/E12/dl/ground}
SCRATCH=${SCRATCH:-$HOME/.cache/rb-agents/E12/scratch-pack}
mkdir -p "$W"
rm -rf "$SCRATCH"; mkdir -p "$SCRATCH"; cp -r data/eras/1944-british "$SCRATCH/"
python3 -I tools/real-ground "$SCRATCH/1944-british" benouville-canal-bridge --lat 49.2420 --lon -0.2765 \
  --width-m 900 --depth-m 700 --date 1944-06-06 --time 00:16 --utc-offset 2 --work "$W" --force
python3 -I tools/gen/1944-benouville/osm_extract.py "$W/benouville-canal-bridge.osm" "$W/osm.json"
python3 -I tools/gen/1944-benouville/gen.py "$W/osm.json" "$W/cover.toml" data/eras/1944-british/scenarios/benouville-canal-bridge.toml
python3 -I tools/gen/1944-benouville/gen.py "$W/osm.json" "$W/cover.toml" data/eras/1944-british/scenarios/benouville-canal-bridge-late.toml --late
