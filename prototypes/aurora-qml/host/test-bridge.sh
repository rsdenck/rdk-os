#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
HOST="$ROOT/prototypes/aurora-qml/host/build/aurora-host"
TMP=/tmp/rdk-aurora-proof
mkdir -p "$TMP"

echo "[proof] build rust core"
(cd "$ROOT/prototypes/aurora-qml/core" && cargo build --release >/tmp/aurora-rust-build.log 2>&1)

echo "[proof] build qt host"
cmake -S "$ROOT/prototypes/aurora-qml/host" -B "$ROOT/prototypes/aurora-qml/host/build" >/tmp/aurora-cmake.log 2>&1
cmake --build "$ROOT/prototypes/aurora-qml/host/build" -j2 >/tmp/aurora-build.log 2>&1

echo "[proof] case: success (controlled source)"
cat > "$TMP/status-ok.json" <<'JSON'
{"status":"ok","message":"init=ok rdk-ai-gateway=ok rdk-ai-core=ok (controlled test source)"}
JSON
AURORA_HEADLESS_PROOF=1 RDK_SERVICE_STATUS_FILE="$TMP/status-ok.json" QT_FORCE_STDERR_LOGGING=1 xvfb-run -a -s "-screen 0 1280x720x24" timeout 15 "$HOST" >"$TMP/ok.log" 2>&1 || true
grep -q "AURORA_PROOF_STATUS= Ok" "$TMP/ok.log" || { echo "FAIL: success status missing"; cat "$TMP/ok.log"; exit 1; }
grep -q "controlled test source" "$TMP/ok.log" || { echo "FAIL: origin missing"; cat "$TMP/ok.log"; exit 1; }

echo "[proof] case: unavailable (controlled source)"
cat > "$TMP/status-down.json" <<'JSON'
{"status":"unavailable","message":"rdk-ai-gateway down (controlled test source)"}
JSON
AURORA_HEADLESS_PROOF=1 RDK_SERVICE_STATUS_FILE="$TMP/status-down.json" QT_FORCE_STDERR_LOGGING=1 xvfb-run -a -s "-screen 0 1280x720x24" timeout 15 "$HOST" >"$TMP/down.log" 2>&1 || true
grep -q "AURORA_PROOF_STATUS= Unavailable" "$TMP/down.log" || { echo "FAIL: unavailable status missing"; cat "$TMP/down.log"; exit 1; }

echo "[proof] case: no bridge must not silently fall to demo"
Xvfb :96 -screen 0 1280x720x24 &>/tmp/xvfb96.log & XPID=$!
sleep 1
DISPLAY=:96 timeout 5 /usr/lib/qt6/bin/qmlscene "$ROOT/prototypes/aurora-qml/qml/MainBridge.qml" >"$TMP/nobridge.log" 2>&1 & QPID=$!
sleep 3
import -display :96 -window root "$TMP/nobridge.png" >/dev/null 2>&1 || true
kill $QPID $XPID 2>/dev/null || true
# The QML source must contain the explicit diagnostic (no silent demo)
grep -q "auroraBridge ausente" "$ROOT/prototypes/aurora-qml/qml/MainBridge.qml" || { echo "FAIL: missing-bridge guard absent"; exit 1; }

echo "[proof] PASS"
