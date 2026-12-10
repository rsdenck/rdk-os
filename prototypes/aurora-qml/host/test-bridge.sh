#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
HOST="$ROOT/prototypes/aurora-qml/host/build/aurora-host"
TMP="${AURORA_PROOF_DIR:-$(mktemp -d /tmp/rdk-aurora-proof.XXXXXX)}"
mkdir -p "$TMP"
TMP="$(cd "$TMP" && pwd)"
echo "[proof] logs: $TMP"

export QT_QPA_PLATFORM=offscreen
export QT_QUICK_BACKEND=software
export QT_FORCE_STDERR_LOGGING=1

echo "[proof] build rust core"
(cd "$ROOT/prototypes/aurora-qml/core" && cargo build --locked --release >"$TMP/rust-build.log" 2>&1) || { cat "$TMP/rust-build.log"; exit 1; }

echo "[proof] build qt host"
cmake -S "$ROOT/prototypes/aurora-qml/host" -B "$ROOT/prototypes/aurora-qml/host/build" >"$TMP/cmake.log" 2>&1 || { cat "$TMP/cmake.log"; exit 1; }
cmake --build "$ROOT/prototypes/aurora-qml/host/build" -j2 >"$TMP/qt-build.log" 2>&1 || { cat "$TMP/qt-build.log"; exit 1; }

if [[ $# -gt 0 ]]; then
    "$ROOT/scripts/kernel-status-from-log.sh" "$1" "$TMP/kernel.status.json"
    export RDK_KERNEL_STATUS_FILE="$TMP/kernel.status.json"
fi

echo "[proof] case: success (controlled source)"
cat > "$TMP/status-ok.json" <<'JSON'
{"status":"ok","message":"init=ok rdk-ai-gateway=ok rdk-ai-core=ok (controlled test source)"}
JSON
AURORA_HEADLESS_PROOF=1 AURORA_PROOF_SCREENSHOT="$TMP/aurora-host.png" RDK_SERVICE_STATUS_FILE="$TMP/status-ok.json" timeout 15 "$HOST" >"$TMP/ok.log" 2>&1 || { cat "$TMP/ok.log"; exit 1; }
grep -q "AURORA_PROOF_STATUS= Ok" "$TMP/ok.log" || { echo "FAIL: success status missing"; cat "$TMP/ok.log"; exit 1; }
grep -q "^AURORA_MOUS_MESSAGE=.*controlled test source" "$TMP/ok.log" || { echo "FAIL: origin missing"; cat "$TMP/ok.log"; exit 1; }

if grep -Eq 'QML.*(Error|loop detected)|ReferenceError|TypeError' "$TMP/ok.log"; then
    cat "$TMP/ok.log"
    exit 1
fi

echo "[proof] case: unavailable (controlled source)"
cat > "$TMP/status-down.json" <<'JSON'
{"status":"unavailable","message":"rdk-ai-gateway down (controlled test source)"}
JSON
AURORA_HEADLESS_PROOF=1 RDK_SERVICE_STATUS_FILE="$TMP/status-down.json" timeout 15 "$HOST" >"$TMP/down.log" 2>&1 || { cat "$TMP/down.log"; exit 1; }
grep -q "AURORA_PROOF_STATUS= Unavailable" "$TMP/down.log" || { echo "FAIL: unavailable status missing"; cat "$TMP/down.log"; exit 1; }

if [[ $# -gt 0 ]]; then
    echo "[proof] case: guest boot and IPC rendered in overview"
    grep -Fx "AURORA_OVERVIEW_BOOT= Boot confirmado" "$TMP/ok.log"
    grep -Ex "AURORA_OVERVIEW_IPC= Ping: [1-9][0-9]* · Recebidos: [1-9][0-9]*" "$TMP/ok.log"
    if grep -Fq '"network_status":"Ipv4Configured"' "$TMP/kernel.status.json"; then
        grep -Fx "AURORA_OVERVIEW_NETWORK= IPv4 configurado por DHCP" "$TMP/ok.log"
    elif grep -Fq '"network_status":"VirtioReady"' "$TMP/kernel.status.json"; then
        grep -Fx "AURORA_OVERVIEW_NETWORK= VirtIO ativo · sem concessão IPv4" "$TMP/ok.log"
    else
        grep -Fx "AURORA_OVERVIEW_NETWORK= Sem dados de rede" "$TMP/ok.log"
    fi
fi

echo "[proof] source check: missing bridge diagnostic"
grep -q "ERRO: auroraBridge ausente" "$ROOT/prototypes/aurora-qml/qml/MainBridge.qml" || { echo "FAIL: missing-bridge guard absent"; exit 1; }

echo "[proof] captura do host: $TMP/aurora-host.png"
echo "[proof] PASS"
