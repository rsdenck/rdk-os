# RDK OS

![RDK OS Logo](img/rdk-os.webp)

## Official Product and Architecture Specification

**Document:** RDK-PRODUCT-001  
**Version:** 0.2.0  
**Status:** Official Project Direction  
**Product:** AI-native Operating System  
**Architecture:** Rust Microkernel / RISC-V 64-bit

---

## 1. Product Vision

RDK OS is an AI-native operating system designed for server infrastructure, workstations and desktop computers.

It combines a Rust-based microkernel, isolated userspace services, capability-based security, post-quantum cryptography, cloud AI integration and an independent graphical environment.

The system must remain independent of individual AI vendors and expose a unified platform for applications, services and AI agents.

## 2. Official Product Decisions

| Decision | Official value |
|---|---|
| Product name | RDK OS |
| Product category | AI-native Operating System |
| Kernel | Custom Rust microkernel |
| Initial architecture | RISC-V 64-bit |
| Required architecture targets | x86-64 (Intel and AMD), AArch64 and RV64; validation tracked per target in ROADMAP.md |
| Initial emulator | QEMU virt |
| Development environment | Linux VM on Proxmox VE |
| AI policy | Cloud-first |
| Initial AI providers | OpenAI and Anthropic |
| AI integration | RDK AI Gateway |
| Local inference | Future optional extension |
| Visual identity | RDK Aurora |
| Cryptographic strategy | Hybrid PQC |
| PQC KEM | ML-KEM-768 |
| PQC signature | ML-DSA-65 |
| Editions | Server and Desktop |

## 3. Product Editions

### RDK OS Server

Headless-first operating system for:
- Infrastructure services
- Cloud and virtualization platforms
- AI Gateway hosting
- Remote administration
- Networking and storage
- Workload management
- Security and observability
- Cluster services

### RDK OS Desktop

Graphical operating system for:
- Workstations
- Developer environments
- AI-assisted applications
- Desktop productivity
- System administration
- Local application execution

Both editions share the same kernel, security architecture, package model, service infrastructure and AI contracts.

## 4. RDK AI Platform

### 4.1 Official AI Policy

RDK OS adopts a cloud-first AI policy.

Initial native AI functionality will prioritize remote AI providers. Local inference is not a dependency of the initial platform.

The architecture must support future local inference adapters without requiring changes to the AI Core contracts.

### 4.2 RDK AI Gateway

The RDK AI Gateway is the central service for AI integration.

Responsibilities:
- Provider abstraction
- Model discovery and registry
- Model routing
- Request normalization
- Response normalization
- Streaming
- Session management
- Context management
- Tool calling
- Provider fallback policies
- Usage accounting
- Credential access
- Audit integration

### 4.3 Provider Adapters

Initial adapters:
- rdk-ai-openai
- rdk-ai-anthropic

Future optional adapters:
- Generic OpenAI-compatible APIs
- Other commercial cloud AI providers
- Local inference providers

Provider-specific functionality must be represented through explicit capability interfaces.

The core must not assume that all providers implement identical APIs or features.

### 4.4 AI Core Modules

- rdk-ai-core
- rdk-ai-gateway
- rdk-ai-provider
- rdk-ai-router
- rdk-ai-context
- rdk-ai-tools
- rdk-ai-mcp
- rdk-ai-identity
- rdk-ai-policy
- rdk-ai-usage
- rdk-ai-audit
- rdk-ai-plugin

### 4.5 AI Security

- Encrypted API credentials.
- No hardcoded provider secrets.
- Capability-based tool authorization.
- Explicit approval for privileged actions.
- Sandboxed plugin execution.
- Configurable data classification.
- Configurable provider data policies.
- Usage quotas and rate limits.
- Auditable privileged operations.
- No unrestricted root access for AI agents.

## 5. RDK AI Request Flow

1. An application sends a request to RDK AI Gateway.
2. Gateway identifies the application and session.
3. Identity and policy services evaluate authorization.
4. Model Router selects an eligible cloud provider.
5. Provider adapter translates the request.
6. Remote provider executes inference.
7. Gateway normalizes the response.
8. Tool Broker evaluates any requested operation.
9. Authorized operations are executed through isolated system services.
10. Context and audit services process the result.
11. The application receives the response.

## 6. RDK Aurora Visual Identity

### RDK Aurora Desktop Preview

[![Aurora: baixar a gravação de tela](img/desktop_fundo.png)](https://raw.githubusercontent.com/rsdenck/rdk-os/main/img/gravacao_tela.webm)

### Gravações do Aurora

| Gravação | Duração | Arquivo |
|---|---|---|
| Demonstração do protótipo no host | 2min32s | [Baixar WebM](https://raw.githubusercontent.com/rsdenck/rdk-os/main/img/gravacao_tela.webm) |
| Tela oficial: gravação complementar | 1min15s | [Baixar WebM](https://raw.githubusercontent.com/rsdenck/rdk-os/main/img/tela_oficial.webm) |

A primeira gravação mostra a esfera MOUS, os painéis de relógio e recursos,
a planilha e as preferências da interface no host local. A capa acima é uma
referência visual do Aurora. Ambos os arquivos estão sem faixa de áudio.

Os links fazem download direto, evitando o limite de prévia do GitHub.
Abra os arquivos em um reprodutor compatível com WebM.

Esta demonstração apresenta a experiência visual do protótipo. A sessão
gráfica nativa iniciada pelo `rdk-kernel` segue em desenvolvimento conforme
o [roadmap](ROADMAP.md) e os [critérios de QA](docs/qa.md).

### Referência visual oficial e temas

O padrão obrigatório do Aurora está em [SISTEMA_GRAFICO.md](graf/SISTEMA_GRAFICO.md).
O [código de referência](graf/Aurora) preserva o dock fixo, vidro, ondas,
ícone oficial e esfera MOUS fornecidos para o projeto.

![Galeria oficial do Aurora](graf/aurora-telas-montagem.png)

Dois temas iniciais, selecionáveis em Preferências: **Aurora Original** e
**Aurora Laranja**. Ambos mantêm a mesma composição e interação.

A implementação está validada no host Qt; a integração aos serviços e à
sessão gráfica do guest segue os marcos M012/M013 do [roadmap](ROADMAP.md).

### 6.5 MOUS

MOUS é o assistente de voz do Aurora. A interface é uma esfera violeta
que aparece sobre o desktop durante a sessão e desaparece em repouso.
O atalho `Ctrl+Alt+M` ativa o protótipo Qt. A sessão Rust já consulta o
snapshot do kernel e aceita uma pergunta complementar sobre a rede.
Veja a [diretriz, execução e critérios de aceite](MOUS.md).

![Orbe violeta de voz sobre o desktop Aurora](img/Orbe%20violeta%20de%20voz%20no%20Aurora.png)

![MOUS ao lado do monitor de CPU e memória](img/MOUS%20mostra%20CPU%20e%20mem%C3%B3ria.png)

![Conceito inicial do MOUS no RDK OS Aurora](img/MOUS.png)

As duas primeiras referências orientam a esfera única e seu deslocamento
ao lado do painel ativo. Os percentuais na imagem do monitor são
ilustrativos. A última imagem registra o conceito inicial com painel.

**Movimento do MOUS pelo Aurora e acompanhamento do painel ativo:**

![Demonstração animada do MOUS se deslocando pelo Aurora](img/MOUS-Aurora-movimento.gif)

**Interação por voz enquanto o MOUS edita uma planilha:**

![Demonstração animada do MOUS editando uma planilha](img/MOUS-editando-planilha.gif)

### 6.1 Official Color Tokens
| Token | Hex |
|---|---|
| aurora-bg | #0B1220 |
| aurora-surface | #14243A |
| aurora-elevated | #1B2D43 |
| aurora-primary | #61D9E8 |
| aurora-ai | #A99BFF |
| aurora-text | #F3F7FC |
| aurora-muted | #AAB8CA |
| aurora-success | #37C99A |
| aurora-warning | #F2B866 |
| aurora-error | #F07178 |

### 6.2 Visual Principles

- Dark-first design.
- Complete light theme.
- Premium and minimal interface.
- Layered surfaces.
- Moderate rounded corners.
- Subtle borders.
- Restrained animations.
- Consistent vector icons.
- Responsive layouts.
- Keyboard-first navigation.

### 6.3 Typography

- Inter or equivalent for interface typography.
- JetBrains Mono for terminal and technical output.

### 6.4 Desktop Components

- rdk-compositor
- rdk-shell
- rdk-launcher
- rdk-dock
- rdk-panel
- rdk-control-center
- rdk-settings
- rdk-window-manager
- rdk-theme-engine
- rdk-ui-kit
- rdk-ai-desktop

The final graphics backend and rendering technology remain subject to a dedicated technical evaluation.

### 6.6 Rede nativa no QEMU

O RDK OS obtém endereço por DHCPv4 e executa um aplicativo de diagnóstico
TCP e UDP no convidado RV64. `./run-qemu.sh --network` expõe o echo em
`127.0.0.1:47030` no host. Veja a [arquitetura e a validação da rede](docs/network.md).

## 7. Security and Cryptography

RDK Crypto is an independent subsystem.

Initial cryptographic design:
- ML-KEM-768
- ML-DSA-65
- X25519 for hybrid key establishment
- HKDF-SHA-384
- AES-256-GCM
- SHA-384 and SHA-3 family

The kernel must not implement heavyweight cryptographic application logic in its critical path.

Cryptographic operations should be provided through isolated userspace services.

External provider TLS security depends on actual endpoint support and interoperable protocols. Internal PQC architecture does not imply that every external connection is post-quantum.

## 8. Official Development Roadmap

**Etapa do kernel:** M005, Serviços Isolados e Falhas, concluído em QEMU
RV64: IPC, isolamento PMP, capabilities atenuadas com revogação, backoff
monotônico e supervisão de dois serviços. M006 segue em validação e
homologação no PVE; consulte o [roadmap de engenharia](ROADMAP.md) e o
[backlog](ISSUES.md).

Os identificadores abaixo pertencem à trilha de produto e segurança e são
independentes dos marcos do kernel. Nessa trilha, M005 representa Secure
Storage e continua pendente.
O protótipo Aurora está em desenvolvimento no host. A sessão gráfica
nativa permanece nos marcos M012 e M013.

- M001: RDK Crypto Foundation
- M002: Crypto Service and IPC
- M003: Trust Root and Boot Verification
- M004: Hybrid Network Security
- M005: Secure Storage
- M006: Signed System Updates
- M007: AI Core and AI Gateway
- M008: OpenAI and Anthropic Providers
- M009: AI Security, Policy and Tool Broker
- M010: MCP and Plugin System
- M011: RDK Server Edition
- M012: Graphics Foundation and Compositor
- M013: RDK Aurora Desktop
- M014: RDK Assistant
- M015: System Integration and Security Audit

### 8.1 Validação de engenharia e CI

A execução [49152147736](https://github.com/rsdenck/rdk-os/actions/runs/49152147736)
aprovou o commit `0ba7a97`: testes Rust, boot RV64, rede, armazenamento e
recuperação, entrada inicial AArch64 e Aurora no host. As etapas exigem
prova funcional e evidências preservadas conforme o [roadmap](ROADMAP.md).

O teste AArch64 foi corrigido para desativar a interface de rede padrão
(`-nic none`), que exigia a ROM `efi-virtio.rom` ausente no runner.
Veja a [análise e a prova da correção](docs/evidence/aarch64-ci-fixed.md).
O job AArch64 também é obrigatório para liberar uma release.

| Plataforma | Estado comprovado |
|---|---|
| RV64 | Kernel com processos U-mode, IPC, preempção e armazenamento assíncrono; [matriz de recuperação validada em QEMU](docs/evidence/storage-recovery.md). M006 continua aberto. |
| AArch64 | [Entrada inicial em QEMU](docs/evidence/aarch64-early-boot.md): stack, BSS e UART. Integração ao núcleo Rust, processos, drivers e instalação pendentes. |
| x86-64 Intel/AMD | Port e instalação pendentes; homologação separada por fornecedor e hardware. |
| Aurora | Protótipo validado no host; sessão gráfica nativa do guest ainda pendente. |

O [preflight do Proxmox](docs/evidence/pve-preflight.md) confirmou suporte
gerenciado a x86-64/AArch64 neste host. Boot RV64 em emulação dentro de uma
VM dedicada e boot nativo de uma VM Proxmox são cenários distintos. Não há
homologação de instalação concluída nesses alvos.

## 9. Architectural Principles

1. Rust-first implementation.
2. Microkernel architecture.
3. Isolated userspace services.
4. Capability-based security.
5. Provider-independent AI contracts.
6. Cloud-first AI policy.
7. No mandatory local inference runtime.
8. No vendor lock-in.
9. PQC-oriented trust architecture.
10. Independent graphical environment.
11. Shared Server and Desktop foundations.
12. No unrestricted AI access to privileged system operations.

## 13. Marco 1: Boot Verificavel (Status: Implementado)

O primeiro marco entrega um binario RV64 que inicializa em QEMU virt, escreve
na UART e tem um teste de boot automatizado. O kernel entra em M-mode com um
unico hart (hart 0). Nenhum firmware externo e usado (carregamento direto
pelo QEMU via -kernel).

### 13.1 Decisoes de Build

| Decisao | Valor |
|---------|-------|
| Arquitetura | RISC-V 64-bit (rv64gc) |
| Alvo Rust | riscv64gc-unknown-none-elf |
| Modo de privilegiio | M-mode |
| Hart ativo | hart 0 (unico) |
| Endereco de carregamento | 0x80200000 |
| Firmware | Nenhum (QEMU -kernel direto) |
| UART | 16550 em 0x10000000 |
| Canal de saida | UART serial (stdio ou arquivo) |

### 13.2 Comandos de Desenvolvimento

Todos os comandos sao executados na raiz do repositorio.

#### Compilar o kernel

```bash
./build.sh
```

Produz `kernel.bin` (imagem binaria bruta) e o ELF em
`target/riscv64gc-unknown-none-elf/release/rdk-kernel`.

#### Executar no QEMU (sem interface grafica)

```bash
./run-qemu.sh
```

Pressione Ctrl+A, X para sair do QEMU.

#### Teste de boot automatizado

```bash
./test-boot.sh [timeout_em_segundos]
```

Padrao: 30 segundos. Executa o QEMU com timeout, guarda o log serial em
`boot.log`, verifica a presença de `RDK:BOOT:OK` e a ausencia de
marcadores de falha (`RDK:BOOT:PANIC`, `RDK:BOOT:SELFTEST_FAIL`).
Encerra o QEMU de forma limpa ao final.

### 13.3 Marcadores de Boot

| Marcador | Significado |
|----------|-------------|
| `RDK:BOOT:OK` | Boot bem-sucedido (após autotestes) |
| `RDK:BOOT:PANIC` | Panico do kernel |
| `RDK:BOOT:SELFTEST_FAIL:BSS_NOT_ZEROED` | Falha: BSS nao zerado |
| `RDK:BOOT:SELFTEST_FAIL:MUTABLE_DATA` | Falha: dado mutavel nao escreve/le |
| `RDK:SELFTEST:START` | Inicio do autoteste |
| `RDK:SELFTEST:BSS_OK` | BSS zerado confirmado |
| `RDK:SELFTEST:MUTABLE_DATA_OK` | Leitura/escrita confirmada |
| `RDK:SELFTEST:DONE` | Autoteste concluido |

### 13.4 Decisoes Visuais (Desktop Futuro)

Para o ambiente desktop em marcos posteriores, registramos as seguintes
decisoes de cor:

- **Laranja DENCK #FF6A00**: acento principal proposto.
- **Violeta Aurora #A99BFF**: acento de IA.
- **Vidro fumê espelhado**: dock e painéis.
- **Ciano #61D9E8**: acento auxiliar da paleta Aurora.

Essas cores sao proposicoes para a interface grafica futura (RDK Aurora)
e nao afetam o kernel deste marco.

## 14. Integracao com Provedores de IA (Marco Futuro)

### 14.1 Estrategia Cloud-First

O RDK OS adota uma estrategia cloud-first para IA. Os primeiros adaptadores
reais previstos sao:

- **OpenAI** (`rdk-ai-openai`)
- **Anthropic** (`rdk-ai-anthropic`)

Estes adaptadores sao documentados no contrato do provedor
(`rdkctl/src/provider.rs`) mas NAO estao implementados neste marco. Neste
marco, o provedor e simulado (`rdk-ai-mock`, deterministico, sem credenciais,
sem chamadas externas de IA).

### 14.2 Credenciais Locais (Nunca Versionar)

As chaves de API dos provedores sao credenciais sensiveis e NUNCA devem ser
versionadas no Git. Elas ficam exclusivamente no arquivo `.env` local do host
desenvolvimento, protegido pelo `.gitignore`:

- `.env`: credenciais reais (NAO versionado, apenas local)
- `.env.example`: exemplo seguro (versionado, sem chaves reais)

Exemplo de fluxo para testar a integracao OpenAI no futuro:

```bash
# 1. Copiar o exemplo para o arquivo local (apenas no host de desenvolvimento)
cp .env.example .env

# 2. Editar .env e inserir a chave real da OpenAI
#    OPENAI_API_KEY=sk-proj-...

# 3. O adaptador rdk-ai-openai le a chave de .env e faz chamadas remotas
#    (futuro, apos implementacao do adaptador real)
```

**Regra de seguranca:** `OPENAI_API_KEY`, `ANTHROPIC_API_KEY` e qualquer outro
segredo devem estar apenas em `.env` (local) e nunca em `git commit`.

**Official product direction:** RDK OS is a cloud-first AI-native operating system with an independent Rust architecture, post-quantum security foundations and the RDK Aurora visual identity.
