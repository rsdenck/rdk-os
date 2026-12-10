#!/usr/bin/env bash
# run-qemu.sh — Inicia o kernel RDK OS no QEMU virt (sem interface gráfica).
#
# Uso: ./run-qemu.sh [argumentos extras do qemu]
#       ./run-qemu.sh --network      (VirtIO e echo TCP/UDP em localhost:47030)
#
# O kernel raw carrega em 0x80000000. A UART usa stdio.
set -euo pipefail

cd "$(dirname "$0")"

QEMU="${QEMU_BIN:-qemu-system-riscv64}"
KERNEL="${KERNEL_BIN:-kernel.bin}"

if [[ ! -f "$KERNEL" ]]; then
  echo "[run-qemu] ERRO: $KERNEL não encontrado. Rode ./build.sh primeiro." >&2
  exit 1
fi

echo "[run-qemu] Iniciando QEMU virt (máquina: virt, CPU: rv64, SMP: 1, RAM: 256M)"
echo "[run-qemu] Kernel: $KERNEL"
echo "[run-qemu] Pressione Ctrl+A, X para sair do QEMU."
echo "------------------------------------------------------------"

NETWORK_ARGS=()
if [[ "${1:-}" == "--network" ]]; then
  port="${RDK_ECHO_HOST_PORT:-47030}"
  NETWORK_ARGS=(
    -global virtio-mmio.force-legacy=false
    -netdev "user,id=rdknet,hostfwd=tcp:127.0.0.1:$port-:47030,hostfwd=udp:127.0.0.1:$port-:47030"
    -device virtio-net-device,netdev=rdknet
  )
  shift
fi

exec "$QEMU" \
  -machine virt \
  -m 256M \
  -smp 1 \
  -cpu rv64 \
  -bios none \
  -kernel "$KERNEL" \
  -display none \
  -serial mon:stdio \
  "${NETWORK_ARGS[@]}" \
  "$@"
