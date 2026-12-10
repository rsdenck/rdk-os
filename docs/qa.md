# QA / Provas Reproduzíveis (RDK OS)

## Linha de base (kernel/QEMU RV64)
- Build: `cd rdk-os && ./build.sh`
- Boot: `cd rdk-os && ./test-boot.sh 15`
- Critério: marcador `RDK:BOOT:OK`, sequência IPC (`RDK:USER:CLI:PONG:OK`) e init supervisor ativo (`RDK:INIT:SUPERVISOR:READY`).

## Prova 1: Integração QML + Qt + Rust (host, headless)
Separada do teste nativo em QEMU.

### Dependências
- Qt 6 (`qt6-base-dev`, `qt6-declarative-dev`), `cmake`, `g++`, `xvfb`, `imagemagick` (import).

### Build
```bash
cd prototypes/aurora-qml/core && cargo build --release
cmake -S prototypes/aurora-qml/host -B prototypes/aurora-qml/host/build
cmake --build prototypes/aurora-qml/host/build -j2
```

### Execução (sucesso, fonte controlada)
```bash
cat > /tmp/status-ok.json <<'JSON'
{"status":"ok","message":"init=ok rdk-ai-gateway=ok rdk-ai-core=ok (controlled test source)"}
JSON
AURORA_HEADLESS_PROOF=1 RDK_SERVICE_STATUS_FILE=/tmp/status-ok.json \
  xvfb-run -a -s "-screen 0 1280x720x24" ./prototypes/aurora-qml/host/build/aurora-host
```
Saída esperada: `AURORA_PROOF_STATUS= Ok` e mensagem com origem `controlled test source`.

### Execução (indisponibilidade)
```bash
cat > /tmp/status-down.json <<'JSON'
{"status":"unavailable","message":"rdk-ai-gateway down (controlled test source)"}
JSON
AURORA_HEADLESS_PROOF=1 RDK_SERVICE_STATUS_FILE=/tmp/status-down.json \
  xvfb-run -a -s "-screen 0 1280x720x24" ./prototypes/aurora-qml/host/build/aurora-host
```
Saída esperada: `AURORA_PROOF_STATUS= Unavailable`.

### Caso sem ponte (não pode cair em demo silencioso)
```bash
xvfb-run -a -s "-screen 0 1280x720x24" /usr/lib/qt6/bin/qmlscene prototypes/aurora-qml/qml/MainBridge.qml
```
Resultado esperado: UI mostra `ERRO: auroraBridge ausente...` (ver `screenshots/aurora-host-no-bridge-error.png`).

### Script automatizado
```bash
./prototypes/aurora-qml/host/test-bridge.sh
```

## Prova 2: Saída gráfica nativa do RDK OS em QEMU RV64
### Evidência nativa guest (serial/UART, comprovada)
```bash
./build.sh
timeout 15 qemu-system-riscv64 -machine virt -m 128M -nographic -bios none -kernel kernel.bin
```
Evidência: `prototypes/aurora-qml/screenshots/aurora-guest-qemu-rv64-2states.txt` (2 estados: `PENDENTE` -> `OK`, origem `IPC_SELFTEST`, mesma execução com boot/IPC/sched).

### Framebuffer gráfico (bloqueado nesta configuração)
Comando/diagnóstico:
```bash
qemu-system-riscv64 -machine virt -m 128M -bios none -kernel kernel.bin -device ramfb -display none
# qemu-system-riscv64: -device ramfb: ramfb device requires fw_cfg with DMA
qemu-system-riscv64 --version
# QEMU emulator version 7.2.22
qemu-system-riscv64 -device help | grep -i gpu
# (sem resultado)
```
Causa comprovada: build/config QEMU sem device GPU e ramfb sem suporte DMA/fw_cfg compatível. Requisito para retomar: QEMU com virtio-gpu/ramfb DMA funcional em riscv64 virt, mais captura screendump/VNC correlacionada à UART.

## Prova 3: UART do convidado na Visão geral do Aurora

Execute na raiz do repositório, com Qt 6 e QEMU RV64 instalados.

```bash
./build.sh
LOG_FILE=/tmp/rdk-desktop-serial.log ./test-boot.sh 10
./prototypes/aurora-qml/host/test-bridge.sh /tmp/rdk-desktop-serial.log
```

O teste converte a UART em `kernel.status.json` e configura
`RDK_KERNEL_STATUS_FILE` para o host Qt. Ele aciona a mesma função QML usada
pelo botão **Verificar serviços** e confere o texto exibido na Visão geral
e no MOUS. A execução gera uma captura do Aurora no host e informa seu
caminho. O estado de serviços usa arquivos controlados para os casos
disponível e indisponível. Os dados de boot e IPC vêm da UART do convidado.

É possível abrir a mesma área de trabalho com o estado exportado do QEMU.

```bash
./scripts/kernel-status-from-log.sh /tmp/rdk-desktop-serial.log /tmp/rdk-kernel.status.json
RDK_KERNEL_STATUS_FILE=/tmp/rdk-kernel.status.json \
  ./prototypes/aurora-qml/host/build/aurora-host
```

O [pipeline CI/CD](ci.md) executa as provas de boot, rede e Aurora e testa
os binários extraídos dos pacotes de distribuição.
