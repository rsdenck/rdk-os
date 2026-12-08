#!/usr/bin/env bash
# test-boot.sh — Teste de boot automatizado do RDK OS no QEMU virt.
#
# Executa o QEMU com timeout, guarda o log serial em um arquivo, verifica a
# presença do marcador de sucesso RDK:BOOT:OK e a ausência de marcadores de
# falha (RDK:BOOT:PANIC, RDK:BOOT:SELFTEST_FAIL). Encerra o QEMU de forma
# limpa ao final.
#
# Uso: ./test-boot.sh [timeout_em_segundos]  (padrão: 30s)
#
set -euo pipefail

cd "$(dirname "$0")"

QEMU="${QEMU_BIN:-qemu-system-riscv64}"
if ! command -v "$QEMU" >/dev/null 2>&1; then
  for p in /usr/bin/qemu-system-riscv64 /usr/local/bin/qemu-system-riscv64; do
    if [ -x "$p" ]; then QEMU="$p"; break; fi
  done
fi
KERNEL="${KERNEL_BIN:-kernel.bin}"
TIMEOUT="${1:-30}"
LOG_FILE="${LOG_FILE:-boot.log}"
PANIC_MARKER="RDK:BOOT:PANIC"
SELFTEST_FAIL_MARKER="RDK:BOOT:SELFTEST_FAIL"
SUCCESS_MARKER="RDK:BOOT:OK"

if [[ ! -f "$KERNEL" ]]; then
  echo "[test-boot] ERRO: $KERNEL não encontrado. Rode ./build.sh primeiro." >&2
  exit 1
fi

echo "[test-boot] Iniciando teste de boot (timeout: ${TIMEOUT}s)"
echo "[test-boot] Log serial: $LOG_FILE"

# Remove log anterior, se existir.
rm -f "$LOG_FILE"

# Inicia o QEMU em segundo plano, capturando a saída serial no log.
"$QEMU" \
  -machine virt \
  -m 256M \
  -smp 1 \
  -cpu rv64 \
  -bios none \
  -kernel "$KERNEL" \
  -nographic \
  -serial file:"$LOG_FILE" \
  >qemu.stdout.log 2>qemu.stderr.log &
QEMU_PID=$!

echo "[test-boot] QEMU iniciado (PID: $QEMU_PID). Aguardando timeout..."

# Aguarda o timeout ou o encerramento natural do QEMU.
sleep "$TIMEOUT"

if kill -0 "$QEMU_PID" 2>/dev/null; then
  echo "[test-boot] Timeout alcançado. Encerrando QEMU (PID: $QEMU_PID)..."
  kill "$QEMU_PID" 2>/dev/null || true
  # Aguarda um pouco e força se necessário.
  sleep 2
  if kill -0 "$QEMU_PID" 2>/dev/null; then
    kill -9 "$QEMU_PID" 2>/dev/null || true
  fi
else
  echo "[test-boot] QEMU encerrou naturalmente antes do timeout."
fi

# Aguarda o término do processo do QEMu.
wait "$QEMU_PID" 2>/dev/null || true

echo "------------------------------------------------------------"
echo "[test-boot] Analisando log serial: $LOG_FILE"

if [[ ! -f "$LOG_FILE" ]]; then
  echo "[test-boot] FALHA: não foi gerado log serial."
  echo "--- qemu.stderr.log ---"
  cat qemu.stderr.log 2>/dev/null || true
  echo "--- qemu.stdout.log ---"
  cat qemu.stdout.log 2>/dev/null || true
  exit 1
fi

LOG_CONTENT="$(cat "$LOG_FILE")"

# Verifica marcador de pânico.
if echo "$LOG_CONTENT" | grep -q "$PANIC_MARKER"; then
  echo "[test-boot] FALHA: marcador de pânico encontrado ($PANIC_MARKER)."
  echo "--- Conteúdo do log ---"
  cat "$LOG_FILE"
  exit 1
fi

# Verifica marcador de falha de autoteste.
if echo "$LOG_CONTENT" | grep -q "$SELFTEST_FAIL_MARKER"; then
  echo "[test-boot] FALHA: marcador de falha de autoteste encontrado ($SELFTEST_FAIL_MARKER)."
  echo "--- Conteúdo do log ---"
  cat "$LOG_FILE"
  exit 1
fi

# Verifica marcador de sucesso.
if echo "$LOG_CONTENT" | grep -q "$SUCCESS_MARKER"; then
  echo "[test-boot] SUCESSO: marcador $SUCCESS_MARKER encontrado no log."
  echo "--- Conteúdo do log ---"
  cat "$LOG_FILE"
  exit 0
fi

# Sem marcador de sucesso: boot inconclusivo / falha.
echo "[test-boot] FALHA: marcador de sucesso ($SUCCESS_MARKER) não encontrado."
echo "--- Conteúdo do log ---"
cat "$LOG_FILE"
exit 1
