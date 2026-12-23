#!/usr/bin/env bash
# Convert the recordings into GIFs small enough for the READMEs.
set -euo pipefail
cd "$(dirname "$0")/.."
for name in demo details cli mcp; do
  ffmpeg -y -loglevel error -i "target/recordings/$name.mp4" -filter_complex \
    "fps=20,scale=1200:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse=dither=bayer:bayer_scale=3" \
    -loop 0 "assets/$name.gif"
done
