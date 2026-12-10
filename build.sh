#!/usr/bin/env bash
# build.sh — Compila o kernel RDK OS para RISC-V 64 bare metal.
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
  cargo build --locked --release --target "$TARGET"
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

echo "[build] Extraindo imagem binária (kernel.bin)..."
"$OBJCOPY" -O binary "$ELF" kernel.bin

echo "[build] Concluído. Imagem: $(pwd)/kernel.bin"
ls -lh kernel.bin
