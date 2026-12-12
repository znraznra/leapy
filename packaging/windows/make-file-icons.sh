#!/bin/sh
# Makes the Windows file icons: one .ico per audio or video type the player
# can be the default for, from the same SVG drawings the Linux package installs
# (data/icons/hicolor/scalable/mimetypes). Needs rsvg-convert and Python with
# Pillow. The 256 px picture is drawn from the SVG and the smaller sizes are
# scaled from it, so the .ico files keep the 256 px entry compressed.
#
#   packaging/windows/make-file-icons.sh [svg-dir] [out-dir]
set -eu
svg_dir=${1:-data/icons/hicolor/scalable/mimetypes}
out_dir=${2:-windows/icons}
mkdir -p "$out_dir"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# The types Settings > File types offers on Windows (see formats::WINDOWS_GLOBS).
for name in audio-mpeg audio-flac audio-ogg audio-x-vorbis+ogg audio-x-wav \
            audio-mp4 audio-aac audio-opus video-mp4 video-x-matroska video-webm \
            video-quicktime video-x-msvideo audio-x-mpegurl audio-x-scpls; do
    rsvg-convert -w 256 -h 256 "$svg_dir/$name.svg" -o "$tmp/$name.png"
    python -c '
import sys
from PIL import Image
sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (256, 256)]
Image.open(sys.argv[1]).convert("RGBA").save(sys.argv[2], format="ICO", sizes=sizes)
' "$tmp/$name.png" "$out_dir/$name.ico"
done
