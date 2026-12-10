# CI e releases do RDK OS Desktop

O workflow [CI/CD do RDK OS](../.github/workflows/boot.yml) roda em
pull requests para `main`, em pushes para `main` e em tags de versão.
O checkout verifica o SHA do evento e preserva o formato de objetos
SHA-256 utilizado pelo repositório. Os builds Cargo usam os dois lockfiles
versionados.

| Verificação | Cobertura |
|---|---|
| Rust e SDK | Testes do workspace de host, parser EDID e núcleo Rust do Aurora |
| Kernel RV64 | ELF com LOAD RX/R/RW e sem RWX, pacote QEMU, boot raw/ELF, init, IPC e negação por capability |
| Rede e drivers | DHCPv4, TCP/UDP IPv4, NDP/UDP IPv6 e identificação PCIe/xHCI |
| Aurora Qt | Ponte QML/Qt/Rust offscreen com a UART do teste de rede, captura e execução do pacote instalado |
| Release | Imagens testadas, metadados do commit e `SHA256SUMS` |

## Validação local

No host de desenvolvimento, instale Rust com o alvo
`riscv64gc-unknown-none-elf` e `llvm-tools-preview`, QEMU RV64,
binutils e GCC cross, Python 3, CMake, compilador C++ e Qt 6.
O host Aurora precisa dos módulos Qt Quick, Controls, Layouts, Templates
e QtQml Workerscript. O workflow contém os nomes dos pacotes Ubuntu.

```bash
cargo test --locked -p rdk-kernel
cargo test --locked --workspace --exclude rdk-kernel
cargo test --locked --manifest-path prototypes/aurora-qml/core/Cargo.toml
./build.sh
./test-boot.sh 10
KERNEL_BIN=target/riscv64gc-unknown-none-elf/release/rdk-kernel ./test-boot.sh 10
python3 scripts/test-network.py --serial-log /tmp/rdk-network.uart
./prototypes/aurora-qml/host/test-bridge.sh /tmp/rdk-network.uart
```

## Empacotamento

Após os builds e testes, empacote os binários locais com uma versão.

```bash
./scripts/package-release.sh kernel dist v0.5.0-dev.1
./scripts/package-release.sh aurora dist v0.5.0-dev.1
```

O pacote QEMU contém o kernel raw, o ELF e o launcher `run-qemu.sh`.
O pacote do Aurora contém `bin/aurora-host`, QML e imagens. Extraia o
arquivo e abra `bin/aurora-host` num host compatível com as bibliotecas Qt
usadas no build. O kernel executa no convidado RV64. A interface Qt do
pacote Aurora executa no host.

## Publicação

A publicação pelo GitHub Pages é proibida neste repositório. Não habilite
Pages nem adicione workflows ou actions para publicar por Pages. Distribua
builds por Releases e artifacts da CI, conforme os fluxos abaixo.

A publicação automática ocorre quando uma tag `vMAIOR.MENOR.PATCH` ou
`vMAIOR.MENOR.PATCH-SUFIXO` chega ao remoto e todos os jobs passam.
Tags com sufixo geram pré-releases. Execute `sha256sum -c SHA256SUMS`
com os dois pacotes no mesmo diretório para conferir os downloads.
