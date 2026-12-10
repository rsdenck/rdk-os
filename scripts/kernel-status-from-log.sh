#!/usr/bin/env bash
# Uso: ./scripts/kernel-status-from-log.sh [boot.log] [kernel.status.json]
set -euo pipefail

LOG="${1:-boot.log}"
OUT="${2:-/run/rdk/kernel.status.json}"

if [[ ! -f "$LOG" ]]; then
  echo "[kernel-status] Log não encontrado: $LOG" >&2
  exit 1
fi

# A UART pode incluir CR e NUL entre os marcadores.
serial=$(tr -d '\000\r' < "$LOG")
boot_ok=false
kernel_message="UART do QEMU: boot sem confirmação"

if grep -Eq '^RDK:(BOOT:(PANIC|SELFTEST_FAIL)|TRAP:unexpected)|:(FAIL|BAD)(:|$)' <<< "$serial"; then
  kernel_message="UART do QEMU: falha registrada"
elif grep -Fxq 'RDK:BOOT:OK' <<< "$serial"; then
  boot_ok=true
  kernel_message="UART do QEMU: boot confirmado"
fi

ipc_ping=$(grep -Fxc 'RDK:USER:CLI:SEND:OK' <<< "$serial" || true)
ipc_recv=$(grep -Fxc 'RDK:USER:SVC:RECV:OK' <<< "$serial" || true)

if grep -Fxq 'RDK:USER:CLI:DENY:OK' <<< "$serial"; then
  kernel_message+=" · negação de IPC confirmada"
fi
if grep -Fxq 'RDK:USER:CLI:PONG:OK' <<< "$serial"; then
  kernel_message+=" · pong confirmado"
fi

# Use the last network event so a lost lease is reflected in the snapshot.
network_status=$(awk '
  BEGIN { status = "Unknown" }
  /^RDK:NET:(VIRTIO:OK|DHCP:DECONFIGURED)$/ { status = "VirtioReady" }
  /^RDK:NET:DHCP:BOUND$/ { status = "Ipv4Configured" }
  END { print status }
' <<< "$serial")

mkdir -p "$(dirname "$OUT")"
temp_file=$(mktemp "${OUT}.XXXXXX")
trap 'rm -f -- "$temp_file"' EXIT
cat > "$temp_file" <<JSON
{"boot_ok":$boot_ok,"kernel_message":"$kernel_message","ipc_ping_count":$ipc_ping,"ipc_recv_count":$ipc_recv,"network_status":"$network_status"}
JSON
mv -fT -- "$temp_file" "$OUT"
echo "[kernel-status] Status gerado em $OUT"
