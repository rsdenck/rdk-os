# Resultados — Correção de Layout Visual RDK Aurora (004.md)

**Data:** 2026-12-09  
**Repositório:** rsdenck/rdk-os  
**Protótipo:** prototypes/aurora-qml (QML + Rust, host x86_64)  
**Status:** Implementação concluída, pronta para revisão local

---

## 1. Ponto de entrada confirmado

- **Executável:** `prototypes/aurora-qml/host/build/aurora-host`
- **Arquivo QML carregado:** `prototypes/aurora-qml/qml/MainBridge.qml` (definido via `AURORA_QML_PATH` no `CMakeLists.txt`)
- **Ponte:** `auroraBridge` (objeto C++ `AuroraBridgeQt` exposto como context property ao QML)
- **Caminho efetivo:** `file:///home/rsdenck/rdkos/rdk-os/prototypes/aurora-qml/qml/MainBridge.qml`

A tela anterior (só Dock + painel central) foi corrigida: agora o layout é uma área de trabalho completa.

---

## 2. Nova organização da cena (área de trabalho)

Para **1280 × 720**:

| Elemento | Posição | Dimensões |
|----------|---------|-----------|
| Barra superior fina | Topo | 1280 × 40 px |
| Linha prateada | Abaixo da barra superior | 1 px |
| Visão geral (janela esquerda) | Esquerda, topo ~21% da altura | ~627 × 430 px (~49% largura) |
| Painel MOUS (janela direita) | Direita, topo ~21% da altura | ~282 × 300 px (~22% largura) |
| Dock inferior centralizado | Baixo, centralizado | ~340 × 88 px |
| Faixa de fundo visível | Acima do dock | Preservada |
| Espaçamento entre janelas | 24 px | — |

Para **1920 × 1080**: mesmo layout proporcional, janelas redimensionadas pelo QML Layout.

---

## 3. Tema comum aplicado

- **Grafite:** `#0B0B0D` (fundo), `#1A1A2E` (janelas/barra superior)
- **Superfícies de leitura sólidas:** janelas com cor sólida `#1A1A2E`
- **Vidro fumê:** `#66101218` (dock), `#44101218` (painéis)
- **Borda prateada fina:** `#33F3F7FC` (dock), `#33A99BFF` (MOUS), `#44F3F7FC` (Visão geral)
- **Reflexos localizados:** reflexo laranja DENCK `#FF6A00` no LauncherIcon (uma vez ao foco)
- **Fundo de ondas:** três camadas retangulares de vidro fumê na metade inferior, acima do dock
- **Modo de movimento reduzido:** `reducedMotion` para pausar animações e reflexo

---

## 4. Elementos provisórios eliminados

| Antes | Depois |
|-------|--------|
| Letras F/S/A no dock | Ícones próprios (Canvas desenhado: pasta, engrenagem, círculo MOUS) |
| Texto "AUTONOMOUS" | Texto "MOUS" em toda a interface |
| Botão genérico "Verificar serviços" | Botão com tema Aurora (fundo laranja `#FF6A00`, texto branco) |
| Recorte da esfera com ondas fora do círculo | Esfera com `clip: true`, ondas contidas dentro do círculo |
| Mensagens sobre Qt/Rust/VNC/ponte no painel principal | Movidas para rodapé de diagnóstico (baixo esquerdo) |
| Indicação de origem ausente | "Origem: Rust via ponte auroraBridge · ..." ou "Fonte: demo local" |

---

## 5. Ponte Qt/Rust preservada

- `auroraBridge` continua exposto pelo C++ como context property
- Fluxo "Verificar serviços" real: QML → `bridge.checkServices()` → Rust `aurora_core_check_services` → atualização de `serviceStatus`/`serviceMessage`
- Dock abre/recolhe painel MOUS via `activeDockItem` + `bridge.sendCommand(FocusDockItem)`
- Foco por teclado (`Keys.onReturnPressed`, `activeFocusOnTab`) e ponteiro (`MouseArea`)
- Controle de voz indicado como "Indisponível (serviço pendente)" quando não há serviço de voz
- Dados do sistema quando disponíveis; indisponibilidade indicada quando faltam

---

## 6. Capturas e comparação (item 6 do 004.md)

### Arquivos gerados

| Arquivo | Descrição |
|---------|-----------|
| `screenshots/aurora-1280x720.png` | Implementação em 1280 × 720 |
| `screenshots/aurora-1280x720-apos-verificar.png` | Após "Verificar serviços" (1280 × 720) |
| `screenshots/aurora-1920x1080.png` | Implementação em 1920 × 1080 |
| `screenshots/aurora-1920x1080-apos-verificar.png` | Após "Verificar serviços" (1920 × 1080) |
| `screenshots/comparacao-lado-a-lado-720.png` | Referência aprovada vs implementação (1280 × 720) |
| `screenshots/comparacao-lado-a-lado-1080.png` | Referência aprovada vs implementação (1920 × 1080) |

### Verificações realizadas

- [x] `host/test-bridge.sh` executado com sucesso (3 casos: sucesso, indisponível, sem ponte)
- [x] Posição do dock: inferior centralizado
- [x] Proporção das janelas: Visão geral ~49%, MOUS ~22% (1280 × 720)
- [x] Fundo visível acima do dock: faixa ampla preservada
- [x] Recorte da esfera: ondas contidas dentro do círculo (`clip: true`)
- [x] Capturas identificadas como execução no host

---

## 7. Próximos passos (revisão local)

- Revisar as capturas em `screenshots/` contra a referência `img/Desktop Aurora - MOUS.png`
- Ajustar proporções por inspeção visual, se necessário
- Commit e push das alterações para revisão no repositório remoto

---

## Comandos de verificação

```bash
# Testes da ponte Qt/Rust
cd prototypes/aurora-qml/host && bash test-bridge.sh

# Testes do núcleo Rust (sem Qt)
cd prototypes/aurora-qml/core && cargo test

# Build do host Qt
cd prototypes/aurora-qml/host && cmake --build build -j4
```
