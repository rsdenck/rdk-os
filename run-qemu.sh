#!/usr/bin/env bash
# run-qemu.sh — Inicia o kernel RDK OS no QEMU virt (sem interface gráfica).
#
# Uso: ./run-qemu.sh [argumentos extras do qemu]
#       ./run-qemu.sh --network      (habilir interface user-mode do QEMU)
#
# O kernel é carregado em 0x80200000 (endereço de carga do QEMU virt) e a
# saída da UART é redirecionada para o stdio (-nographic -serial stdio).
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

# Verificar se rede foi solicitada
NETWORK_MODE=""
if [[ "${1:-}" == "--network" ]]; then
  NETWORK_MODE="-net user"
  shift
fi

exec "$QEMU" \
  -machine virt \
  -m 256M \
  -smp 1 \
  -cpu rv64 \
  -bios none \
  -kernel "$KERNEL" \
  -nographic \
  -serial stdio \
  $NETWORK_MODE \
  "$@"
