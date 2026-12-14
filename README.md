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

## Arquitetura completa e estado de integração

O diagrama reúne a implementação atual e a arquitetura de destino. As áreas
representam fronteiras de execução ou responsabilidades; cada caixa não é,
necessariamente, um microsserviço independente. Linhas contínuas indicam relações
presentes no código ou nas provas existentes; linhas pontilhadas indicam
integrações planejadas ou ainda sem validação completa. Setas representam
chamadas, dependências e fluxo de dados, não a ordem de inicialização.

| Identificação visual | Significado |
|---|---|
| Borda laranja | Funcionalidade demonstrada no guest RV64, com o escopo indicado no nó. |
| Borda cinza | Código ou protótipo de host; não comprova serviço nativo no guest. |
| Borda tracejada | Componente ou integração de destino ainda pendente. |
| Borda âmbar | Prova parcial ou preparação de plataforma. |
| Borda verde | Validação, evidências e distribuição. |

```mermaid
flowchart TD
    USER["Usuário"]

    subgraph HOST["Host de desenvolvimento: protótipos e ferramentas"]
        direction TB
        UI["Aurora QML / Qt Quick<br/>Obsidiana e Alvorada"]
        UX["HUD, dock, janelas, Nexus<br/>Terminal e Central de Controle"]
        MOUS["MOUS<br/>Interação, estado e contexto"]
        BRIDGE["Ponte Qt em C++ e núcleo Rust<br/>Processo do protótipo"]
        VOICE["Voz local no host<br/>Vosk, parecord e espeak"]
        HOSTOS["APIs do host<br/>Arquivos, métricas e subprocessos"]
        SNAPSHOT["rdkctl / ponte de diagnóstico<br/>UART e snapshot do guest"]
        UI --> UX
        UI --> MOUS
        UI --> BRIDGE
        MOUS --> BRIDGE
        BRIDGE --> VOICE
        BRIDGE --> HOSTOS
    end

    subgraph AI["IA: componentes de host e integrações pendentes"]
        CORE["rdk-ai-core<br/>Contratos, snapshot e política"]
        GATEWAY["rdk-ai-gateway<br/>Roteamento e caminhos simulados"]
        ADAPTERS["Adaptadores e payloads<br/>Ollama e NVIDIA"]
        LOCAL["Inferência local<br/>Ollama externo ao RDK"]
        CLOUD["Provedores externos<br/>OpenAI, Anthropic e outros"]
        GATEWAY --> CORE
        GATEWAY -.-> ADAPTERS
        ADAPTERS -.-> LOCAL
        GATEWAY -.-> CLOUD
    end

    subgraph NATIVE["Arquitetura nativa planejada: sessão e serviços userspace"]
        SESSION["Gerenciador de sessão Aurora<br/>Identidade e ciclo de vida"]
        GRAPHICS["Compositor Aurora em Rust<br/>Superfícies, foco e entrada"]
        QTGUEST["Runtime Qt Quick no guest<br/>Backend gráfico e recursos"]
        NATIVEMOUS["MOUS nativo: plano de controle<br/>Gestão, voz, contexto e recuperação"]
        MANIFEST["Manifesto técnico versionado<br/>Kernel, RDKFS, serviços e autoridade"]
        PROVIDERSESSION["Sessão do provedor escolhido<br/>Autenticação e capacidades verificadas"]
        AUDIO["Serviço de áudio e voz local<br/>Captura, STT, TTS e reprodução"]
        POLICY["Identidade e política de sessão<br/>Permissões, quotas e auditoria"]
        BROKER["Tool Broker<br/>Ação e alvo autorizados"]
        CONFIRM["Confirmação específica<br/>Efeitos externos e administrativos"]
        FILES["Arquivos e VFS<br/>Namespaces, mounts e handles"]
        RDKFS["RDKFS: sistema de arquivos próprio em Rust<br/>Codec no_std inicial; serviço e volume pendentes"]
        NETWORK["Serviço de rede<br/>Sockets de apps, DNS e firewall"]
        PROTO["RDK PROTO<br/>Serviço nativo entre servidores RDK"]
        PROTOREF["Referência externa: rsdenck/rdk-proto<br/>Go experimental; baseline global com falha"]
        PEERS["Servidores RDK OS remotos<br/>Identidade e autoridade no destino"]
        APPS["Catálogo de aplicações nativas<br/>Contratos e SDK do RDK"]
        ESSENTIAL["Essenciais<br/>Files, Terminal, Settings, Monitor e sessão"]
        OFFICE["RDK Office<br/>Writer, Sheets, Slides, PDF e documentos"]
        INTERNET["Internet e comunicação<br/>Browser, Mail, Chat, Meet e Sync"]
        CREATIVE["Multimídia e criatividade<br/>Player, Image, Video e Audio editor"]
        DEVELOPMENT["Desenvolvimento e infraestrutura<br/>Code, Git, SSH, VMs e Containers"]
        SECURITY["Segurança e privacidade<br/>Vault, Auth, Firewall e Backup"]
        AIAPPS["Aplicações e serviços de IA<br/>Memory, Vision, Workflows e Context"]
        WEBENGINE["rdk-web-engine<br/>Conteúdo web em processos isolados"]
        WEBSEARCH["rdk-web-search<br/>Fachada de consulta web"]
        SEARCHCORE["rdk-search<br/>Motor central de pesquisa"]
        RESEARCH["rdk-research<br/>Plano, evidências e síntese"]
        CRAWLER["rdk-crawler<br/>Coleta de páginas autorizadas"]
        INDEX["rdk-index<br/>Índices públicos e locais separados"]
        RANK["rdk-rank<br/>Relevância e procedência"]
        SEMANTIC["rdk-semantic<br/>Recuperação por significado"]
        DNS["rdk-dns<br/>Resolução, cache e fallback"]
        SEARCHPROVIDERS["Provedores de pesquisa e APIs<br/>Fontes externas configuradas"]
        ACTIONS["rdk-actions / rdk-workflows<br/>Ações tipadas e jobs assíncronos"]
        SYSTEM["Serviços do sistema<br/>Dispositivos, tempo e energia"]
        UPDATES["Instalador e pacotes assinados<br/>Atualização, rollback e recuperação"]
        CRYPTO["Criptografia e confiança<br/>Entropia, chaves, TLS e PQC planejados"]
        CREDS["Credenciais e segredos<br/>Armazenamento protegido e rotação"]
        HEALTH["Diagnóstico e auditoria nativos<br/>Saúde, quotas e eventos"]
        SDK["Runtime e SDK de aplicações<br/>ABI, loader ELF e isolamento"]
        SESSION -.-> QTGUEST
        QTGUEST -.-> GRAPHICS
        SESSION -.-> NATIVEMOUS
        NATIVEMOUS -.-> AUDIO
        MANIFEST -.-> NATIVEMOUS
        NATIVEMOUS -.-> PROVIDERSESSION
        PROVIDERSESSION -.-> GATEWAY
        NATIVEMOUS -.-> POLICY
        APPS -.-> POLICY
        POLICY -.-> BROKER
        BROKER -.-> CONFIRM
        CONFIRM -.-> BROKER
        BROKER -.-> FILES
        FILES -.-> RDKFS
        RDKFS -.-> ABI
        BROKER -.-> NETWORK
        BROKER -.-> SYSTEM
        BROKER -.-> APPS
        BROKER -.-> UPDATES
        APPS -.-> ESSENTIAL
        APPS -.-> OFFICE
        APPS -.-> INTERNET
        APPS -.-> CREATIVE
        APPS -.-> DEVELOPMENT
        APPS -.-> SECURITY
        APPS -.-> AIAPPS
        INTERNET -.-> WEBENGINE
        WEBENGINE -.-> NETWORK
        NATIVEMOUS -.-> RESEARCH
        RESEARCH -.-> WEBSEARCH
        RESEARCH -.-> GATEWAY
        WEBSEARCH -.-> SEARCHCORE
        SEARCHCORE -.-> SEARCHPROVIDERS
        SEARCHCORE -.-> INDEX
        SEARCHCORE -.-> SEMANTIC
        SEMANTIC -.-> INDEX
        SEARCHCORE -.-> CRAWLER
        CRAWLER -.-> NETWORK
        NETWORK -.-> DNS
        CRAWLER -.-> WEBENGINE
        CRAWLER -.-> INDEX
        SEARCHCORE -.-> RANK
        RANK -.-> RESEARCH
        NATIVEMOUS -.-> ACTIONS
        ACTIONS -.-> POLICY
        ACTIONS -.-> BROKER
        OFFICE -.-> ACTIONS
        APPS -.-> GRAPHICS
        GATEWAY -.-> CREDS
        CREDS -.-> CRYPTO
        UPDATES -.-> CRYPTO
        POLICY -.-> HEALTH
        SYSTEM -.-> HEALTH
        NATIVEMOUS -.-> PROTO
        PROTOREF -.-> PROTO
        PROTO -.-> NETWORK
        PROTO -.-> PEERS
        APPS -.-> SDK
        APPS -.-> FILES
        APPS -.-> NETWORK
    end

    subgraph UMODE["Guest RV64: processos U-mode demonstrados"]
        INIT["Init supervisor<br/>Eventos, backoff e restart"]
        CLIENTS["Serviços e clientes de prova<br/>IPC, permissões e concorrência"]
        INIT --> CLIENTS
    end

    subgraph KERNEL["rdk-kernel atual: Rust no_std em M-mode, QEMU RV64"]
        ABI["Traps e syscalls<br/>Validação de buffers e identidade"]
        CAPS["Handles e capabilities<br/>Direitos, delegação e revogação"]
        IPC["Endpoints IPC<br/>Filas limitadas e bloqueio/wake"]
        SCHED["Processos e scheduler<br/>Preempção por timer CLINT"]
        MEM["Memória física e isolamento PMP<br/>Estruturas Sv39 parciais"]
        KTODO["Maturidade do kernel pendente<br/>Páginas recuperáveis, IRQs e SMP"]
        STORAGE["Serviço de armazenamento no kernel<br/>IPC assíncrono, sessões e recuperação"]
        NETSTACK["Rede no kernel: smoltcp<br/>DHCPv4, TCP/UDP e IPv6 link-local"]
        BLOCK["Driver VirtIO Block<br/>DMA, leitura, escrita e flush"]
        ETHERNET["Driver VirtIO Ethernet<br/>DMA RX/TX e polling limitado"]
        PROBE["PCI e rdk-usb xHCI<br/>Descoberta e capacidades"]
        UART["UART<br/>Boot e diagnóstico serial"]
        ABI --> CAPS
        CAPS --> IPC
        IPC --> SCHED
        ABI --> SCHED
        SCHED --> MEM
        MEM -.-> KTODO
        SCHED -.-> KTODO
        IPC --> STORAGE
        STORAGE --> BLOCK
        SCHED --> NETSTACK
        NETSTACK --> ETHERNET
        SCHED --> UART
    end

    subgraph PORTS["Plataformas e expansão de drivers"]
        RV["RV64 QEMU virt<br/>Boot e serviços validados"]
        ARM["AArch64 QEMU virt<br/>Entrada inicial: stack, BSS e PL011"]
        X86["x86-64 Intel e AMD<br/>Boot, UEFI, APIC e port pendentes"]
        DEVICES["Drivers restantes<br/>Vídeo, HID, áudio, NVMe e energia"]
        EDID["rdk-hdmi<br/>Parser EDID isolado"]
        HW["Hardware físico<br/>Homologação por CPU e dispositivo"]
        RV -.-> ARM
        RV -.-> X86
        EDID -.-> DEVICES
        DEVICES -.-> HW
        X86 -.-> HW
        ARM -.-> HW
    end

    subgraph QA["Construção, observabilidade e distribuição"]
        CI["GitHub Actions<br/>Rust, RV64, armazenamento, AArch64 e Qt"]
        EVIDENCE["UART, capturas e PoCs<br/>Commit, plataforma e resultado"]
        RELEASE["Artefatos e GitHub Releases<br/>Publicação condicionada à CI"]
        PVE["Proxmox<br/>Preflight validado; boot nativo pendente"]
        CI --> EVIDENCE
        CI --> RELEASE
        PVE -.-> X86
        PVE -.-> RV
    end

    USER --> UI
    USER -.-> SESSION
    BRIDGE -.-> SNAPSHOT
    SNAPSHOT --> UART
    SNAPSHOT -.-> UI
    UI -.-> QTGUEST
    MOUS -.-> NATIVEMOUS
    GRAPHICS -.-> ABI
    AUDIO -.-> ABI
    SDK -.-> ABI
    FILES -.-> ABI
    NETWORK -.-> ABI
    SYSTEM -.-> ABI
    UPDATES -.-> ABI
    INIT -.-> SESSION
    INIT --> ABI
    CLIENTS --> ABI
    BLOCK --> RV
    ETHERNET --> RV
    PROBE --> RV
    UART --> RV
    RV --> EVIDENCE
    CI --> RV
    CI --> ARM
    CI --> UI
    CI --> CORE
    RELEASE -.-> UPDATES

    classDef guest fill:#11141C,stroke:#FF7A18,color:#F4F6FB;
    classDef host fill:#171B25,stroke:#9AA6BA,color:#F4F6FB;
    classDef planned fill:#0A0C12,stroke:#5E697B,color:#9AA6BA,stroke-dasharray:5 4;
    classDef early fill:#1E2430,stroke:#FFC24B,color:#F4F6FB;
    classDef evidence fill:#11141C,stroke:#46D6A0,color:#F4F6FB;
    class ABI,CAPS,IPC,SCHED,MEM,STORAGE,NETSTACK,BLOCK,ETHERNET,PROBE,UART,INIT,CLIENTS,RV guest;
    class UI,UX,MOUS,BRIDGE,VOICE,HOSTOS,SNAPSHOT,CORE,GATEWAY,ADAPTERS,PROTOREF host;
    class SESSION,GRAPHICS,QTGUEST,NATIVEMOUS,MANIFEST,PROVIDERSESSION,AUDIO,POLICY,BROKER,CONFIRM,FILES,RDKFS,NETWORK,PROTO,PEERS,APPS,SYSTEM,UPDATES,SDK,ESSENTIAL,OFFICE,INTERNET,CREATIVE,DEVELOPMENT,SECURITY,AIAPPS,WEBENGINE,WEBSEARCH,SEARCHCORE,RESEARCH,CRAWLER,INDEX,RANK,SEMANTIC,DNS,SEARCHPROVIDERS,ACTIONS,CRYPTO,CREDS,HEALTH,KTODO,LOCAL,CLOUD,X86,DEVICES,HW planned;
    class ARM,EDID,PVE early;
    class CI,EVIDENCE,RELEASE evidence;
```

**Fronteiras que precisam ser preservadas:**

- A interface, o MOUS e os provedores de IA não recebem acesso direto a DMA ou
  hardware. Na arquitetura nativa, ações passam por autorização e contratos IPC;
  capabilities e buffers são verificados pelo kernel.
- Confirmações devem estar vinculadas à ação e ao alvo. Conteúdo de páginas,
  arquivos, e-mails e respostas de IA permanece dado sem autoridade para executar
  operações. A política do serviço responsável continua obrigatória.
- O serviço de armazenamento e a pilha de rede atuais residem no kernel. Sua
  presença não comprova a separação em microsserviços userspace. Armazenamento
  tem IPC assíncrono e recuperação testada; a rede ainda não oferece a API
  completa de sockets para aplicações nativas.
- Qt, voz, subprocessos e métricas do protótipo usam o host. A ponte de snapshot
  não equivale à execução nativa do Aurora no guest. A execução de shell no host
  também não comprova isolamento por capabilities do RDK.
- O gateway tem caminhos simulados e adaptadores parciais. Um nome de provedor,
  variável de ambiente ou política PQC não comprova uma chamada externa nem um
  túnel criptográfico funcional. Inferência e efeitos externos exigem validação
  nos serviços correspondentes.
- AArch64 comprova apenas a entrada inicial; x86-64 Intel/AMD, instalação em
  disco, Aurora nativo e homologação física permanecem etapas independentes.
  CI verde não fecha esses critérios automaticamente.

Fontes: [catálogo de aplicações](APPLICATIONS.md), [roadmap](ROADMAP.md), [IPC e capabilities](docs/capabilities.md),
[ABI](docs/abi.md), [armazenamento](docs/storage-ipc.md),
[recuperação](docs/evidence/storage-recovery.md), [rede](docs/network.md),
[MOUS](MOUS.md), [padrão gráfico oficial](graf/SISTEMA_GRAFICO.md) e
[preflight Proxmox](docs/evidence/pve-preflight.md).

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

### Catálogo de aplicações nativas

O [catálogo completo](APPLICATIONS.md) define nomes técnicos, inspirações,
responsabilidades, dependências e critérios de aceite. São requisitos de
produto; a integração nativa de cada aplicação ainda exige prova no guest.

| Família | Componentes previstos |
|---|---|
| Essenciais do Aurora | 12: arquivos, terminal, configurações, monitor, calculadora, relógio, calendário, captura, clipboard, busca, notificações e loja. |
| RDK Office | 8: Writer, Sheets, Slides, PDF, Notes, Draw, Tasks e Markdown. |
| Internet e comunicação | 8 aplicações, mais engine/fachada web e seis componentes internos do RDK Search. |
| Multimídia e criatividade | 9 aplicações para reprodução, criação, edição e captura. |
| Infraestrutura e desenvolvimento | 12 aplicações para código, Git, protocolos, virtualização e operação. |
| Segurança e privacidade | 10 aplicações e serviços de proteção e administração. |
| IA | 12 componentes para MOUS, memória, voz, visão, agentes e workflows. |
| Bibliotecas próprias | 14 APIs compartilhadas, incluindo UI, IPC, arquivos, rede, mídia, ações e SDK. |

O navegador é dividido em `rdk-browser` (interface), `rdk-web-engine`
(renderização isolada) e `rdk-web-search` (fachada web do motor `rdk-search`).
O editor `rdk-audio` é distinto do driver e do serviço de áudio do sistema.

**Fluxo de integração previsto:** “MOUS, crie uma planilha com meus gastos
mensais, organize por categoria, gere um gráfico e exporte em PDF.”
O MOUS coordena `rdk-sheets`, a exportação Office, `rdk-pdf`, `rdk-files`
e `rdk-notify`, com progresso visível, permissões por recurso e resultado
conferido nos arquivos. O [fluxo detalhado](APPLICATIONS.md#12-fluxo-de-aceite-planilha-gráfico-e-pdf)
exige cálculos corretos, abertura dos documentos e persistência após reinício.

### MOUS: IA controladora nativa

O [MOUS é o plano de controle nativo do RDK OS](MOUS_CONTROL_PLANE.md).
O usuário escolhe provedor/modelo e conecta token ou conta por mecanismo
oficial suportado pelo adaptador. O provedor recebe o contexto técnico do
sistema e participa da gestão por planos e ações executados pelo runtime
local, com autoridade da sessão, resultados reais e recuperação rastreável.

O manifesto descreve kernel, RDKFS, serviços, drivers, operações e regras de
gestão observadas. Credenciais permanecem no cofre. O contrato inicial está
em `rdk-ai-core::control_plane`; conexão universal, inventário e execução
nativa ainda exigem integração e PoC no guest.

### RDK PROTO: comunicação entre servidores

O [RDK PROTO](RDK_PROTO.md) será o protocolo nativo de comunicação entre
servidores RDK OS. A [referência externa](https://github.com/rsdenck/rdk-proto)
está em Go, com nomes internos RS Protocol. A integração nativa e o porte
Rust exigem perfil de interoperabilidade, identidade mútua e recuperação.

A referência é experimental, com criptografia própria sem auditoria. Na
revisão examinada, o teste global também encontrou imports ausentes em dois
programas de teste. [Resultado preservado](docs/evidence/rdk-proto-reference.md).
O protocolo não está integrado ao kernel/guest nem validado para produção.

### RDKFS: sistema de arquivos próprio

O [RDKFS](RDKFS.md) será desenvolvido em Rust para serviços isolados do
microkernel, com integridade, recuperação e integração autorizada com IA.
A biblioteca inicial `rdkfs` é `no_std` e valida um superbloco experimental.
Volume, montagem, arquivos, ferramentas e integração ao guest ainda estão
pendentes. A persistência de setores VirtIO Block não comprova arquivos RDKFS.

### RDK Search e autonomia de pesquisa

O [subsistema RDK Search](RDK_SEARCH.md) define motor, crawler, índice,
ranking, pesquisa semântica, DNS e inteligência de pesquisa. O MOUS poderá
pesquisar sem abrir o navegador, usando conectores disponíveis e autorizados,
comparar evidências e responder com fontes e lacunas explícitas.

Resolvedores como `1.1.1.1`, `8.8.8.8` e `9.9.9.9` resolvem nomes de domínio;
não são motores de conteúdo. A política configura preferência e fallback.
Acesso a dados privados e uso de inferência remota exigem o escopo autorizado.
Este pipeline é planejado e ainda exige implementação e PoC nativa.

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
monotônico e supervisão de dois serviços. M006 segue em validação. [Permissões ELF](docs/evidence/elf-permissions.md) passaram em firmware isolado e processos U-mode no QEMU RV64. O [teste de CPU e memória](docs/evidence/cpu-memory.md) confirmou a entrada em repouso e a devolução das 80 páginas dos cinco processos dinâmicos. Ainda faltam testes prolongados sob pressão, proteção da imagem do kernel em operação, IRQs de dispositivos e homologação no PVE. Consulte o [roadmap de engenharia](ROADMAP.md) e o
[backlog](ISSUES.md).

As provas recentes do M006 incluem [recuperação após fragmentação física](docs/evidence/m006-memory-fragmentation.md), [carga concorrente UDP sem perdas na faixa testada](docs/evidence/network-queue64.md) e [recuperação do armazenamento VirtIO](docs/evidence/storage-recovery-refresh.md). As execuções correspondentes da CI passaram: [memória](https://github.com/rsdenck/rdk-os/actions/runs/49372221199), [rede](https://github.com/rsdenck/rdk-os/actions/runs/49368149308) e [armazenamento](https://github.com/rsdenck/rdk-os/actions/runs/49366624600). A carga UDP ainda apresentou RTT p95 de 1167 ms. Permanecem pendentes concorrência prolongada de memória, redução de latência, saturação de rede, proteção W^X do kernel durante operação, IRQs de dispositivos e homologação no PVE.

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
