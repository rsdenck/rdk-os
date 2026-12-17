#!/usr/bin/env bash
# build.sh: Compila o kernel RDK OS para RISC-V 64 bare metal.
#
# Produz:
#   kernel/target/riscv64gc-unknown-none-elf/release/rdk-kernel (ELF)
#   kernel.bin                                            (imagem binária bruta, raiz do repo)
set -euo pipefail

cd "$(dirname "$0")"

TARGET="riscv64gc-unknown-none-elf"

echo "[build] Compilando kernel para $TARGET (release)..."
# Build dentro de kernel/ para que o .cargo/config.toml (linker + linker.x)
# resolva os caminhos relativos corretamente.
(
  cd kernel
  if [[ "${RDK_NET_DIAGNOSTICS:-0}" == 1 && "${RDK_SPIN_STRESS:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features net-diagnostics,spin-stress
  elif [[ "${RDK_NET_DIAGNOSTICS:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features net-diagnostics
  elif [[ "${RDK_SPIN_STRESS:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features spin-stress
  elif [[ "${RDK_NET_IRQ_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features net-irq-selftest
  elif [[ "${RDK_STORAGE_RECOVERY_IRQ_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features storage-recovery-irq-selftest
  elif [[ "${RDK_STORAGE_IRQ_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features storage-irq-selftest
  elif [[ "${RDK_STORAGE_SESSION_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features storage-session-selftest
  elif [[ "${RDK_OOM_RECOVERY_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features oom-recovery-selftest
  elif [[ "${RDK_STORAGE_RECOVERY_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features storage-recovery-selftest
  elif [[ "${RDK_STORAGE_SOAK_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features storage-soak-selftest
  elif [[ "${RDK_STORAGE_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features storage-selftest
  elif [[ "${RDK_BLOCK_SELFTEST:-0}" == 1 ]]; then
    cargo build --locked --release --target "$TARGET" --features block-selftest
  else
    cargo build --locked --release --target "$TARGET"
  fi
)

# Localiza o rust-objcopy do toolchain ativo (fornecido por llvm-tools-preview).
# É uma ferramenta do HOST, não do target.
HOST="$(rustc -vV | sed -n 's/^host: //p')"
SYSROOT="$(rustc --print sysroot)"
OBJCOPY="$SYSROOT/lib/rustlib/${HOST}/bin/rust-objcopy"
if [[ ! -x "$OBJCOPY" ]]; then
  OBJCOPY="$(find "$SYSROOT/../.." -name rust-objcopy -type f 2>/dev/null | head -n 1)"
fi
if [[ ! -x "$OBJCOPY" ]]; then
  echo "[build] ERRO: rust-objcopy não encontrado." >&2
  echo "[build] Instale o componente llvm-tools-preview: rustup component add llvm-tools-preview" >&2
  exit 1
fi

ELF="target/${TARGET}/release/rdk-kernel"
if [[ ! -f "$ELF" ]]; then
  echo "[build] ERRO: ELF não encontrado em $ELF" >&2
  exit 1
fi

# Raw QEMU boot ignores ELF segment permissions, but distributed ELF images
# must keep executable memory non-writable for loaders that enforce them.
READELF="riscv64-linux-gnu-readelf"
if ! command -v "$READELF" >/dev/null 2>&1; then
  echo "[build] ERRO: $READELF não encontrado; instale binutils-riscv64-linux-gnu." >&2
  exit 1
fi
if ! "$READELF" -lW "$ELF" | awk '
  $1 == "LOAD" {
    flags = $7 $8 $9
    gsub(/[^RWE]/, "", flags)
    if (index(flags, "W") && index(flags, "E")) bad = 1
    if (index(flags, "R") && index(flags, "E") && !index(flags, "W")) rx = 1
    if (index(flags, "R") && !index(flags, "W") && !index(flags, "E")) ro = 1
    if (index(flags, "R") && index(flags, "W") && !index(flags, "E")) rw = 1
  }
  END { exit (bad || !rx || !ro || !rw) }
'; then
  echo "[build] ERRO: ELF deve ter segmentos LOAD RX, R e RW separados, sem segmento RWX." >&2
  "$READELF" -lW "$ELF" >&2 || true
  exit 1
fi

echo "[build] Extraindo imagem binária (kernel.bin)..."
"$OBJCOPY" -O binary "$ELF" kernel.bin

echo "[build] Concluído. Imagem: $(pwd)/kernel.bin"
ls -lh kernel.bin
