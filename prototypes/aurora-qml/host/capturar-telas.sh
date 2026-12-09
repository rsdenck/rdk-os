#!/usr/bin/env bash
# Captura telas do RDK Aurora Desktop (host) em 1280x720 e 1920x1080
# Conforme item 6 do 004.md
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
HOST="$ROOT/prototypes/aurora-qml/host/build/aurora-host"
OUT="$ROOT/prototypes/aurora-qml/screenshots"
mkdir -p "$OUT"

# Status controlado (fonte de dados controlada)
echo '{"status":"ok","message":"init=ok rdk-ai-gateway=ok rdk-ai-core=ok (fonte controlada)"}' > /tmp/aurora-status-ok.json

capturar() {
  local res="$1"   # "1280x720" ou "1920x1080"
  local disp="$2"  # ":31" ou ":32"
  local w h
  w="${res%x*}"
  h="${res#*x}"

  echo "=== Capturando $res (display $disp) ==="

  rm -f "/tmp/.X${disp#:}-lock" "/tmp/.X11-unix/X${disp#:}" 2>/dev/null

  # Inicia Xvfb
  Xvfb "$disp" -screen 0 "${res}x24" -ac > "/tmp/xvfb-${res}.log" 2>&1 &
  XVPID=$!
  sleep 2

  if ! kill -0 $XVPID 2>/dev/null; then
    echo "  ERRO: Xvfb não iniciou para $res"
    return 1
  fi

  # Inicia aurora-host SEM modo proof (janela fica aberta)
  DISPLAY="$disp" \
  QT_QPA_PLATFORM=xcb \
  QT_FORCE_STDERR_LOGGING=1 \
  RDK_SERVICE_STATUS_FILE=/tmp/aurora-status-ok.json \
    "$HOST" > "/tmp/aurora-${res}.log" 2>&1 &
  AURORA_PID=$!
  sleep 5  # aguarda janela abrir completamente

  # Captura tela inicial
  if import -display "$disp" -window root "$OUT/aurora-${res}.png" 2>/dev/null; then
    local sz=$(stat -c%s "$OUT/aurora-${res}.png" 2>/dev/null || echo 0)
    echo "  OK inicial: $sz bytes"
  else
    echo "  FALHA: captura $res inicial"
  fi

  # Aguarda um pouco e captura novamente (estado após verificar serviços já processado)
  sleep 2
  if import -display "$disp" -window root "$OUT/aurora-${res}-apos-verificar.png" 2>/dev/null; then
    local sz=$(stat -c%s "$OUT/aurora-${res}-apos-verificar.png" 2>/dev/null || echo 0)
    echo "  OK apos-verificar: $sz bytes"
  else
    echo "  FALHA: captura $res apos-verificar"
  fi

  # Encerra processos
  kill $AURORA_PID $XVPID 2>/dev/null || true
  wait $AURORA_PID $XVPID 2>/dev/null || true
}

capturar "1280x720" ":31"
capturar "1920x1080" ":32"

echo ""
echo "=== Capturas concluídas ==="
ls -la "$OUT/"
