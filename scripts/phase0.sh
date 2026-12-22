#!/usr/bin/env bash
# Phase 0 feasibility gate — eksperimen Linux/WebKitGTK.
# Dibutuhkan: Xvfb, ffmpeg, gst-inspect-1.0, python3-gi, dbus-daemon.
# Opsional: PHASE0_GST_PLUGIN_PATH untuk direktori plugin GStreamer tambahan.
set -uo pipefail
cd "$(dirname "$0")/.."

ROOT="$PWD"
EXP_DIR="$ROOT/experiments/phase0-isolation"
TAURI="$EXP_DIR/target/debug/tauri_gate"
RAW="$EXP_DIR/target/debug/phase0-isolation"
RECIPE_MIGRATE="$EXP_DIR/target/debug/recipe_migration"
TMP_ROOT="${PHASE0_TMP:-/tmp/opencode}"
if [ ! -d "$TMP_ROOT" ]; then TMP_ROOT="${TMPDIR:-/tmp}"; fi
WORK="$(mktemp -d "$TMP_ROOT/phase0-run-XXXXXX")"

PASS=0
FAIL=0

cleanup() {
  if [ -n "${MOCK_PID:-}" ]; then kill "$MOCK_PID" 2>/dev/null || true; fi
  if [ -n "${DBUS_PID:-}" ]; then kill "$DBUS_PID" 2>/dev/null || true; fi
  case "${RAW_TMP:-}" in
    */ferdium-phase0-*)
      if [ "${PHASE0_KEEP:-0}" != "1" ]; then rm -rf "$RAW_TMP"; fi
      ;;
  esac
  if [ "${PHASE0_KEEP:-0}" = "1" ]; then
    echo "-- log disimpan di $WORK"
  else
    rm -rf "$WORK"
  fi
}
trap cleanup EXIT

pass() { echo "PASS  $1"; PASS=$((PASS + 1)); }
fail() { echo "FAIL  $1"; FAIL=$((FAIL + 1)); }

show_log() {
  local log="$1"
  grep -E '^(PASS|FAIL|--|    |==>|NOTIFY|READY|OK |MISSING)' "$log" || tail -20 "$log"
}

run_gate() {
  local label="$1" timeout_s="$2"
  shift 2
  local log="$WORK/$(echo "$label" | tr ' /+' '___').log"
  LAST_LOG="$log"
  timeout "$timeout_s" "$@" >"$log" 2>&1
  local code=$?
  echo "==> $label"
  show_log "$log"
  if [ "$code" -eq 0 ] && ! grep -q '^FAIL$' "$log"; then
    pass "$label"
  else
    fail "$label (exit=$code)"
  fi
}

XVFB=(xvfb-run -a --server-args="-screen 0 1280x800x24" env -u WAYLAND_DISPLAY GDK_BACKEND=x11 WEBKIT_DISABLE_COMPOSITING_MODE=1)

echo "==> build eksperimen"
if ! cargo build --manifest-path "$EXP_DIR/Cargo.toml" --bins >"$WORK/build.log" 2>&1; then
  cat "$WORK/build.log"
  fail "build eksperimen Phase 0"
  echo "-- ringkasan: $PASS pass, $FAIL fail"
  exit 1
fi

# 1. Fixture mentah WebKitGTK: isolasi lokal + persistensi localStorage.
run_gate "isolasi WebKitGTK mentah (fixture)" 90 \
  "${XVFB[@]}" PHASE0_SCHEME=file "$RAW"
RAW_LOG="$LAST_LOG"
DATA_DIR="$(sed -n 's/^-- direktori data: //p' "$RAW_LOG" | tail -1)"
RAW_TMP="$DATA_DIR"
if [ -n "$DATA_DIR" ]; then
  INSPECT_LOG="$WORK/raw-inspect.log"
  echo "==> buka ulang direktori B (fixture)"
  timeout 90 "${XVFB[@]}" PHASE0_SCHEME=file PHASE0_INSPECT="$DATA_DIR/account-b" \
    "$RAW" >"$INSPECT_LOG" 2>&1
  INSPECT_CODE=$?
  show_log "$INSPECT_LOG"
  if [ "$INSPECT_CODE" -eq 0 ] && grep -q '"B"' "$INSPECT_LOG"; then
    pass "persistensi localStorage B (fixture)"
  else
    fail "persistensi localStorage B (fixture)"
  fi
else
  fail "tidak menemukan direktori data fixture"
fi

# 2. Tauri data_directory + HTTPS cookie/localStorage lintas restart.
ISO_BASE="$WORK/tauri-isolation"
run_gate "isolasi HTTPS Tauri (dua akun, origin sama)" 120 \
  "${XVFB[@]}" PHASE0_MODE=isolation PHASE0_BASE="$ISO_BASE" \
  PHASE0_ISOLATION_URL="https://example.com/" "$TAURI"
run_gate "restart Tauri: cookie + localStorage per akun bertahan" 120 \
  "${XVFB[@]}" PHASE0_MODE=isolation-inspect PHASE0_BASE="$ISO_BASE" \
  PHASE0_ISOLATION_URL="https://example.com/" "$TAURI"

# 3. Prototipe 3 layanan nyata + kill satu WebKitWebProcess.
run_gate "3 layanan (WhatsApp/Slack/Gmail) + kill web process" 150 \
  "${XVFB[@]}" PHASE0_MODE=services PHASE0_BASE="$WORK/services" "$TAURI"

# 4. Notifikasi web -> native (org.freedesktop.Notifications tiruan).
echo "==> browser web -> native notification"
DBUS_OUT="$WORK/dbus.addr"
if dbus-daemon --session --fork --print-address=1 --print-pid=1 >"$DBUS_OUT" 2>"$WORK/dbus.err"; then
  DBUS_ADDRESS="$(sed -n '1p' "$DBUS_OUT")"
  DBUS_PID="$(sed -n '2p' "$DBUS_OUT")"
  export DBUS_SESSION_BUS_ADDRESS="$DBUS_ADDRESS"
  python3 "$EXP_DIR/mock_notify.py" >"$WORK/mock-notify.log" 2>&1 &
  MOCK_PID=$!
  for _ in $(seq 1 50); do
    grep -q '^READY$' "$WORK/mock-notify.log" 2>/dev/null && break
    sleep 0.1
  done
  NOTE_LOG="$WORK/notification.log"
  timeout 90 "${XVFB[@]}" PHASE0_MODE=notification PHASE0_BASE="$WORK/notify" \
    "$TAURI" >"$NOTE_LOG" 2>&1
  NOTE_CODE=$?
  show_log "$NOTE_LOG"
  grep '^NOTIFY ' "$WORK/mock-notify.log" || true
  if [ "$NOTE_CODE" -eq 0 ] && ! grep -q '^FAIL$' "$NOTE_LOG" \
    && grep -q '^NOTIFY .*notifikasi web ke native' "$WORK/mock-notify.log"; then
    pass "notifikasi web -> native D-Bus"
  else
    fail "notifikasi web -> native D-Bus (exit=$NOTE_CODE)"
  fi
  kill "$MOCK_PID" 2>/dev/null || true
  unset MOCK_PID
  kill "$DBUS_PID" 2>/dev/null || true
  unset DBUS_PID
  unset DBUS_SESSION_BUS_ADDRESS
else
  cat "$WORK/dbus.err"
  fail "menjalankan session D-Bus untuk notifikasi"
fi

# 5. Media/codec: render H.264/AAC (MP4) dan VP8/Opus (WebM) di WebKitGTK.
echo "==> media/codec"
MEDIA_DIR="$WORK/media"
mkdir -p "$MEDIA_DIR"
cp "$EXP_DIR/media.html" "$MEDIA_DIR/media.html"
if [ -n "${PHASE0_GST_PLUGIN_PATH:-}" ]; then
  export GST_PLUGIN_PATH="$PHASE0_GST_PLUGIN_PATH"
fi
MISSING=()
for element in qtdemux matroskademux avdec_h264 avdec_aac avdec_vp8 avdec_opus; do
  if ! gst-inspect-1.0 "$element" >/dev/null 2>&1; then
    MISSING+=("$element")
  fi
done
if [ "${#MISSING[@]}" -gt 0 ]; then
  echo "PRASYARAT HILANG: GStreamer tanpa elemen: ${MISSING[*]}"
  echo "Pasang paket gst-plugins-good/gst-libav atau set PHASE0_GST_PLUGIN_PATH."
fi
if command -v ffmpeg >/dev/null 2>&1 \
  && ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i testsrc=size=320x180:rate=15 \
    -f lavfi -i sine=frequency=440:sample_rate=48000 -t 1 \
    -c:v libx264 -pix_fmt yuv420p -profile:v baseline -c:a aac -b:a 64k \
    -movflags +faststart "$MEDIA_DIR/media-h264.mp4" \
  && ffmpeg -hide_banner -loglevel error -y \
    -f lavfi -i testsrc=size=320x180:rate=15 \
    -f lavfi -i sine=frequency=440:sample_rate=48000 -t 1 \
    -c:v libvpx -b:v 200k -c:a libopus -b:a 64k \
    "$MEDIA_DIR/media-vp8.webm"; then
  run_gate "render H.264/AAC + VP8/Opus di WebKitGTK" 90 \
    "${XVFB[@]}" PHASE0_MODE=media PHASE0_BASE="$WORK/media-data" \
    PHASE0_MEDIA_URL="file://$MEDIA_DIR/media.html" "$TAURI"
else
  echo "ffmpeg tidak tersedia atau gagal membuat fixture media"
  fail "render media (fixture gagal dibuat)"
fi

# 6. Migrasi satu resep lama ke manifest v2.
echo "==> migrasi resep lama"
if [ -f /opt/ferdium-bin/recipes/whatsapp.tar.gz ]; then
  mkdir -p "$WORK/legacy-whatsapp"
  tar -xzf /opt/ferdium-bin/recipes/whatsapp.tar.gz -C "$WORK/legacy-whatsapp"
  LEGACY_PKG="$WORK/legacy-whatsapp/package.json"
else
  LEGACY_PKG="$EXP_DIR/fixtures/legacy-whatsapp.package.json"
fi
run_gate "migrasi resep legacy WhatsApp -> manifest v2" 30 \
  "$RECIPE_MIGRATE" "$LEGACY_PKG" "$WORK/whatsapp.toml"

echo "-- ringkasan Phase 0 (Linux/WebKitGTK): $PASS pass, $FAIL fail"
if [ "$FAIL" -gt 0 ]; then
  exit 1
fi
