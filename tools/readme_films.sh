#!/bin/sh
# Joins the pictures of `readme_film_test` into the GIFs and the video of the README.
# It needs ffmpeg.
set -eu
cd "$(dirname "$0")/.."
mkdir -p docs/videos
list=build/films/readme.txt
: > "$list"
for name in draw try film ideas; do
    from="build/films/readme_$name/%04d.png"
    ffmpeg -loglevel error -y -framerate 30 -i "$from" -filter_complex \
        "fps=15,scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
        "docs/images/$name.gif"
    ffmpeg -loglevel error -y -framerate 30 -i "$from" -c:v libx264 -crf 20 -pix_fmt yuv420p \
        "build/films/readme_$name.mp4"
    echo "file 'readme_$name.mp4'" >> "$list"
done
ffmpeg -loglevel error -y -f concat -i "$list" -c copy -movflags +faststart docs/videos/yuragi.mp4
