#!/usr/bin/env bash
set -u
ROOT=/home/izzudd/Dev/inkfront
export PATH=$HOME/.cargo/bin:$HOME/.local/bin:$PATH
pgrep -f "Xvfb :98" >/dev/null || { (setsid Xvfb :98 -screen 0 2400x1080x24 >/tmp/xvfb98.log 2>&1 &); sleep 2; }
mkdir -p /tmp/wide_shots
for NAME in "$@"; do
  pkill -x inkfront 2>/dev/null; sleep 0.3
  DISPLAY=:98 LIBGL_ALWAYS_SOFTWARE=1 INKFONT_WIN=2400x1080 INKFONT_SHOT="$NAME" INKFONT_SAVE_DIR=/tmp/inkfront_shot_save "$ROOT/target/release/inkfront" >/tmp/ink_wide_$NAME.log 2>&1 &
  APP=$!
  sleep 6
  ffmpeg -loglevel error -y -f x11grab -video_size 2400x1080 -draw_mouse 0 -i :98.0 -frames:v 1 "/tmp/wide_shots/$NAME.png" </dev/null
  kill "$APP" 2>/dev/null; wait "$APP" 2>/dev/null
  echo "shot $NAME $(ls -la /tmp/wide_shots/$NAME.png 2>/dev/null | awk '{print $5}')"
done
