#!/usr/bin/env bash
# Capture a screenshot of a scripted app state under Xvfb (software GL).
# usage: scripts/shoot.sh <shot-name> [output.png]
set -u
NAME="${1:?shot name}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${2:-$ROOT/shots/ink_${NAME}.png}"
mkdir -p "$(dirname "$OUT")"
export DISPLAY="${INKFRONT_DISPLAY:-:99}"
pgrep -x Xvfb >/dev/null || { (setsid Xvfb "$DISPLAY" -screen 0 1280x720x24 >/tmp/xvfb.log 2>&1 &); sleep 2; }
DISP_NUM="${DISPLAY#:}"
pkill -x inkfront 2>/dev/null
sleep 0.3
# Launch the game directly (not through `timeout`) so $APP is the real pid and can be killed.
LIBGL_ALWAYS_SOFTWARE=1 INKFONT_SHOT="$NAME" INKFONT_SAVE_DIR=/tmp/inkfront_shot_save \
  "$ROOT/target/release/inkfront" >"/tmp/ink_shot_$NAME.log" 2>&1 &
APP=$!
sleep 4.5
if command -v ffmpeg >/dev/null 2>&1; then
  ffmpeg -loglevel error -y -f x11grab -video_size 1280x720 -draw_mouse 0 -i "$DISPLAY.0" -frames:v 1 "$OUT"
elif command -v import >/dev/null 2>&1; then
  import -window root "$OUT"
else
  echo "error: need ffmpeg or ImageMagick import to capture screenshots" >&2
  kill "$APP" 2>/dev/null
  wait "$APP" 2>/dev/null
  exit 1
fi
kill "$APP" 2>/dev/null
wait "$APP" 2>/dev/null
echo "$OUT"
