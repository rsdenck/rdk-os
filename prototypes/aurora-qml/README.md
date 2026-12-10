# Aurora QML Prototype (M013)

Primeiro incremento do RDK Aurora com **QML para UI** e **Rust para lógica/estado**.

## Estrutura
- `core/`: crate Rust `aurora-core` (estado da sessão, transições, validação). Compila e testa sem Qt.
- `qml/`: interface Qt Quick (`Main.qml`, `Dock.qml`, `LauncherIcon.qml`, `AutonomousPanel.qml`).
- `bridge/`: notas de integração (ponte QML<->Rust).

## O que foi validado (host)
- Núcleo Rust: transições de estado AUTONOMOUS, reflexo do launcher (uma vez ao foco), pausa por invisível/reduced-motion, fluxo "Verificar serviços" com estado `Checking -> Ok/Unavailable`.
- QML: fontes do protótipo criadas (não executadas neste ambiente headless sem runtime Qt).

## Testar (Rust, sem Qt)
```bash
cd prototypes/aurora-qml/core
cargo test
```

## Executar UI (requer Qt 5/6 + QtQuick no host)
```bash
# Exemplo (host com Qt instalado):
qmlscene prototypes/aurora-qml/qml/Main.qml
```
> No protótipo host, "Verificar serviços" usa fonte DEMO explícita no núcleo Rust (`demo_check_services`).
> Na integração nativa, conectar ao contrato IPC `service.status`.

## Fronteira QML / Rust
- QML: layout, vidro fumê, foco, animações, reflexo laranja no launcher, esfera AUTONOMOUS.
- Rust (`aurora-core`): `AuroraState`, `UiCommand`, `AutonomousEvent`, `ServiceStatus`, validação e transições.
- Ponte (próximo passo): expor `AuroraCore` como objeto observável (Qt/QML via C++ bridge mínima ou `qmetaobject-rs`/`cxx-qt` conforme versão Qt). A ponte é a única camada com dependência Qt.

## Caminho para execução nativa (QEMU RV64 / RDK OS)
Dependências para portar Qt Quick ao guest:
1. Runtime C++ (libstdc++/libcxx) e toolchain RV64 para userspace.
2. Loop de eventos + backend de plataforma (QPA) integrado ao compositor/entrada/apresentação do Aurora.
3. Renderização 2D por software inicial (custo menor que GPU); avaliar Qt Quick software renderer.
4. Fonte/input/evdev (ou protocolo Aurora) mapeados para QPA.
5. Empacotamento do runtime Qt no image do RDK OS.

**Status:** protótipo funcional no host (fontes QML + núcleo Rust testado). Execução nativa em QEMU RV64 **não comprovada** neste incremento (Qt/runtime ausente no guest). Qt/QML permanece fora do caminho crítico de boot.

## Captura visual (host, comprovada)
- Ambiente: host `ve-one` (Proxmox VE), headless, captura offscreen via `xvfb-run` + Qt6 `qmlscene` (`/usr/lib/qt6/bin/qmlscene`).
- Evidência: `screenshots/aurora-main.png` (dock + launcher + painel AUTONOMOUS) e `screenshots/aurora-service-ok.png` (estado `service.status: Ok` / `Executando`, representando estado atualizado pelo fluxo Rust).
- Limite: captura feita no host (não no guest QEMU RV64). Entrada por teclado não automatizada nesta captura.

## Integração QML + Qt + Rust no host (comprovada)
- Executável Qt 6 mínimo: `host/main.cpp` + `host/CMakeLists.txt` (compila `AuroraBridgeQt`, linka `libaurora_core.a`, registra `auroraBridge` antes de carregar `MainBridge.qml`).
- Build:
  - `cd prototypes/aurora-qml/core && cargo build --release`
  - `cmake -S prototypes/aurora-qml/host -B prototypes/aurora-qml/host/build && cmake --build prototypes/aurora-qml/host/build -j2`
- Execução headless (prova): `AURORA_HEADLESS_PROOF=1 RDK_SERVICE_STATUS_FILE=/tmp/status.json xvfb-run -a -s "-screen 0 1280x720x24" ./prototypes/aurora-qml/host/build/aurora-host`
- Fluxo validado: ação "Verificar serviços" (QML) -> `auroraBridge.checkServices()` (Qt/C++) -> `aurora_core_check_services`/fonte de estado configurada (Rust) -> UI atualizada pela ponte.
- Casos: sucesso e indisponibilidade (fonte controlada por `RDK_SERVICE_STATUS_FILE`, identificada na mensagem). Diferente de consulta IPC real do serviço RDK no guest.
- Falha explícita: sem `auroraBridge` a UI mostra erro e não cai em demo silencioso (`screenshots/aurora-host-no-bridge-error.png`).
- Evidência: `screenshots/aurora-host-bridge-ok.png`, logs `AURORA_PROOF_STATUS/MESSAGE/AUTONOMOUS`.
- Teste automatizado headless: `./prototypes/aurora-qml/host/test-bridge.sh`.

## Evidência nativa no guest QEMU RV64 (comprovada, serial/UART)
- Ambiente: QEMU `virt` RV64 (`-bios none -kernel kernel.bin`, QEMU 7.2.22), captura de serial UART.
- Evidência (2 estados): `screenshots/aurora-guest-qemu-rv64-2states.txt` e `screenshots/aurora-guest-qemu-rv64-2states.png`.
  - `RDK:AURORA:STATE=1 service.status=PENDENTE`
  - `RDK:AURORA:STATE=2 service.status=OK origem=IPC_SELFTEST`
- Marcadores da mesma execução: `RDK:FB:AURORA:OK`, `RDK:BOOT:OK`, IPC ping/pong/deny, saída dos processos de teste e `RDK:INIT:SUPERVISOR:READY`.
- Limite: **não é janela Qt/QML renderizada no guest**. É prova nativa de execução/estado no guest QEMU RV64 via UART.

## Framebuffer gráfico nativo no guest (bloqueado, causa comprovada)
- Tentativa: `qemu-system-riscv64 -machine virt -m 128M -bios none -kernel kernel.bin -device ramfb -display none`
- Diagnóstico observado (QEMU 7.2.22): `qemu-system-riscv64: -device ramfb: ramfb device requires fw_cfg with DMA`
- `qemu-system-riscv64 -device help | grep -i gpu` não retorna dispositivo GPU nesta build.
- Groundwork no kernel: `kernel/src/fb.rs` (ramfb/fw_cfg + painel Aurora) integrado; seguro como no-op quando indisponível.
- Requisito concreto para retomar: build QEMU com dispositivo gráfico funcional no alvo riscv64 virt (virtio-gpu ou ramfb com fw_cfg DMA suportado) + driver de framebuffer/kernel que confirme escrita de pixels + captura screendump/VNC correlacionada à UART da mesma execução.

## Critério de "QML nativo entregue" (pendente)
- Captura da janela renderizada pelo convidado QEMU RV64.
- Entrada de teclado funcional.
- Evidência de estado atualizado por Rust no guest.
