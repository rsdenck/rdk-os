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
grep -Fx 'AURORA_WALLPAPER_READY= true' "$TMP/ok.log"
grep -q "AURORA_PROOF_STATUS= Ok" "$TMP/ok.log" || { echo "FAIL: success status missing"; cat "$TMP/ok.log"; exit 1; }
grep -q "^AURORA_SERVICE_MESSAGE=.*controlled test source" "$TMP/ok.log" || { echo "FAIL: origin missing"; cat "$TMP/ok.log"; exit 1; }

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

echo "[proof] MOUS overlay and voice adapter contracts"
cat > "$TMP/transcriber" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
count=0
if [[ -f "$MOUS_FIXTURES/count" ]]; then read -r count < "$MOUS_FIXTURES/count"; fi
printf '%s\n' "$((count + 1))" > "$MOUS_FIXTURES/count"
case "$count" in
  0) printf 'MOUS, estado do sistema\n' ;;
  1) printf 'MOUS, mostre o consumo de CPU e memória\n' ;;
  2) printf 'agora veja minha internet\n' ;;
  3) printf 'MOUS, fique no canto direito\n' ;;
  4) printf 'consumo de CPU e memória\n' ;;
  5) printf 'envie um e-mail\n' ;;
  *) exec sleep 6 ;;
esac
SH
cat > "$TMP/speaker" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
cat >> "$MOUS_FIXTURES/spoken.txt"
printf '\n' >> "$MOUS_FIXTURES/spoken.txt"
exec sleep 0.70
SH
chmod +x "$TMP/transcriber" "$TMP/speaker"
printf '0\n' > "$TMP/count"
: > "$TMP/spoken.txt"
AURORA_MOUS_PROOF=1 AURORA_MOUS_SCREENSHOT="$TMP/mous-host.png" MOUS_FIXTURES="$TMP" \
    RDK_MOUS_TRANSCRIBER="$TMP/transcriber" RDK_MOUS_SPEAKER="$TMP/speaker" \
    timeout 15 "$HOST" >"$TMP/mous.log" 2>&1 || { cat "$TMP/mous.log"; exit 1; }
for state in Ouvindo Processando Executando Falando Repouso; do
    grep -Fx "AURORA_MOUS_STATE= $state" "$TMP/mous.log"
done
test -s "$TMP/mous-host.png"
test "$(wc -l < "$TMP/spoken.txt")" -eq 6
grep -Fx 'AURORA_MOUS_PLACEMENT= Performance false' "$TMP/mous.log"
grep -Fx 'AURORA_MOUS_PLACEMENT= Network false' "$TMP/mous.log"
grep -Fx 'AURORA_MOUS_PLACEMENT= Network true' "$TMP/mous.log"
grep -Fx 'AURORA_MOUS_PLACEMENT= Performance true' "$TMP/mous.log"
grep -Fq 'ainda não publica medições de CPU e memória' "$TMP/spoken.txt"
grep -Fq "não está autorizada" "$TMP/spoken.txt"
grep -Fx 'AURORA_MOUS_FOCUS_KEPT= true' "$TMP/mous.log"
if [[ $# -gt 0 ]] && grep -Fq '"network_status":"Ipv4Configured"' "$TMP/kernel.status.json"; then
    grep -Fx "O convidado recebeu um endereço IPv4 por DHCP." "$TMP/spoken.txt"
fi
if grep -Eq 'QML.*(Error|loop detected)|ReferenceError|TypeError' "$TMP/mous.log"; then
    cat "$TMP/mous.log"
    exit 1
fi

echo "[proof] MOUS unavailable capture"
env -u RDK_MOUS_TRANSCRIBER -u RDK_MOUS_SPEAKER AURORA_MOUS_PROOF=1 \
    timeout 10 "$HOST" >"$TMP/mous-no-audio.log" 2>&1 || { cat "$TMP/mous-no-audio.log"; exit 1; }
grep -Fx 'AURORA_MOUS_STATE= Falha' "$TMP/mous-no-audio.log"
if grep -Fxq 'AURORA_MOUS_STATE= Falando' "$TMP/mous-no-audio.log"; then
    echo "FAIL: estado de fala sem adaptador de captura"
    exit 1
fi

echo "[proof] source check: missing bridge diagnostic"
grep -q "ERRO: auroraBridge ausente" "$ROOT/prototypes/aurora-qml/qml/MainBridge.qml" || { echo "FAIL: missing-bridge guard absent"; exit 1; }

echo "[proof] captura do host: $TMP/aurora-host.png"
echo "[proof] PASS"
