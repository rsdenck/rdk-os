#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 3 ]]; then
  echo "Uso: $0 {kernel|aurora} DIRETORIO_DESTINO VERSAO" >&2
  exit 2
fi

kind="$1"
output="$2"
version="$3"
if [[ ! "$version" =~ ^[a-zA-Z0-9][a-zA-Z0-9._+-]*$ ]]; then
  echo "Versão inválida: $version" >&2
  exit 2
fi

root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$output"
output="$(cd "$output" && pwd)"
cd "$root"

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
case "$kind" in
  kernel)
    package="rdk-os-${version}-qemu-rv64"
    ;;
  aurora)
    case "$(uname -m)" in
      x86_64) architecture=x86_64 ;;
      aarch64) architecture=aarch64 ;;
      *) echo "Arquitetura do host não suportada" >&2; exit 2 ;;
    esac
    package="rdk-aurora-${version}-linux-${architecture}"
    ;;
  *) echo "Tipo de pacote desconhecido: $kind" >&2; exit 2 ;;
esac

staging="$work/$package"
mkdir -p "$staging"
install -m 644 LICENSE "$staging/LICENSE"
case "$kind" in
  kernel)
    install -m 644 kernel.bin "$staging/kernel.bin"
    install -m 644 target/riscv64gc-unknown-none-elf/release/rdk-kernel "$staging/rdk-kernel.elf"
    install -m 755 run-qemu.sh "$staging/run-qemu.sh"
    install -m 644 docs/network.md "$staging/network.md"
    ;;
  aurora)
    cmake --install prototypes/aurora-qml/host/build --prefix "$staging"
    install -m 644 docs/ci.md "$staging/ci.md"
    ;;
esac

{
  printf 'version=%s\ncommit=%s\n' "$version" "$(git rev-parse HEAD)"
  rustc --version
} > "$staging/BUILD-INFO"

source_epoch="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$source_epoch" \
  -C "$work" -cf - "$package" | gzip -n > "$work/$package.tar.gz"
install -m 644 "$work/$package.tar.gz" "$output/$package.tar.gz"
printf '%s\n' "$output/$package.tar.gz"
