# RDK-OS: Roadmap de Desenvolvimento

**Projeto:** RDK OS: Sistema Operacional AI-First Completo  
**Repositório:** https://github.com/rsdenck/rdk-os  
**Arquitetura:** microkernel Rust. RISC-V 64-bit validado em QEMU. Porte x86-64 para Intel e AMD planejado.\
**Plataformas de teste:** QEMU `virt` para RV64. QEMU `q35` com UEFI para o porte x86-64.\
**Ambiente de Desenvolvimento:** Linux VM on Proxmox VE  
**Versão Atual:** 0.5.0-dev (Marcos 1-5 concluídos; M006 em andamento)
**CI/CD:** pipeline para testes Rust, kernel RV64, TCP/UDP, PCIe/xHCI, Aurora e publicação por tags. Ver [CI e releases](docs/ci.md).
**Última atualização:** M005 concluído: capabilities transferíveis atenuadas e revogáveis, backoff exponencial com `rdtime` e dois serviços supervisionados simultaneamente validados em QEMU RV64.

---
- ✅ Integrar o papel de parede padrão fornecido em `img/desktop_fundo.png` ao host e ao pacote Aurora.
- ✅ Validar DHCPv4 e echo TCP/UDP no convidado RV64 via VirtIO, com portas encaminhadas para o loopback do host
- ✅ Estrutura de fundação: camada base grafite + gradiente suave, pronta para animação futura de ondas

## Índice

1. [Visão Geral](#1-visão-geral)
2. [Entregas validadas e estado dos marcos](#2-entregas-validadas-e-estado-dos-marcos)
3. [Próximos Marcos](#3-próximos-marcos)
4. [Detalhamento por Marco](#4-detalhamento-por-marco)
5. [Critérios de Entrega](#5-critérios-de-entrega)
6. [Riscos e Mitigações](#6-riscos-e-mitigações)
7. [Cronograma Estimado](#7-cronograma-estimado)
8. [Referências](#8-referências)
9. [Portabilidade e cobertura funcional do kernel](#portabilidade-e-cobertura-funcional-do-kernel)

---

## 1. Visão Geral

O RDK OS é um sistema operacional AI-First completo, projetado para servidor, workstation e desktop. Combina um microkernel em Rust, arquitetura RISC-V 64-bit, paginação Sv39, capacidades baseadas em segurança, integração com IA cloud-first (OpenAI, Anthropic) e ambiente gráfico independente (RDK Aurora).

### Princípios Arquiteturais

1. Rust-first implementation
2. Microkernel architecture
3. Isolated userspace services
4. Capability-based security
5. Provider-independent AI contracts
6. Cloud-first AI policy (transporte PQC-only; sem TLS/cripto clássica no stack RDK OS)
7. No mandatory local inference runtime
8. No vendor lock-in
9. PQC-oriented trust architecture

### Integração Visual - Logo RDK Aurora

- ✅ Implementar primeira animação nativa da logo oficial no RDK Aurora
- ✅ Usar logo circular oficial do repositório como fonte
- ✅ Preservar arco branco, abertura e quatro segmentos
- ✅ Preparar base transparente e máscaras para iluminação do arco interno e segmentos
- ✅ No launcher: ao receber foco por teclado/mouse, fazer reflexo laranja DENCK #FF6A00 percorrer arco uma única vez
- ✅ Acender quatro segmentos suavemente em sequência e voltar ao estado estático
- ✅ Usar backend 2D nativo do Aurora; suspender animação quando componente invisível
- ✅ Oferecer versão estática para movimento reduzido
- ✅ Reservar transição para esfera de água violeta do AUTONOMOUS quando painel e eventos reais estiverem disponíveis
- ✅ Validar em QEMU RV64: capturar ícone em repouso, durante reflexo e após recuperar estado estático
- ✅ Registrar configuração do QEMU e medir custo da animação em relação ao ícone estático
- ✅ A imagem da LOGO (rdk_logo_unica.webp) deve ser IGUAL, PORÉM COM OS EFEITOS DESCritos acima
10. Independent graphical environment
11. Shared Server and Desktop foundations

### Edições

- **RDK OS Server:** Headless-first para infraestrutura, cloud, virtualização, AI Gateway hosting
- **RDK OS Desktop:** Gráfico para estações de trabalho, desenvolvimento assistido por IA, produtividade

---

## Redes e Portas Padrão (proposta, origem: 002.md)

> Rascunho de identidade de rede própria do RDK OS. Transporte preferencial: QUIC/UDP para sessões interativas, TLS/PQC conforme política do projeto (padrão PQC-only no stack RDK OS). Portas sugeridas acima de 1024 para evitar privilégios elevados históricos.

O diagnóstico de rede usa `47030/tcp` e `47030/udp` no convidado.
A [prova automatizada](docs/network.md) verifica DHCPv4, TCP e UDP em IPv4,
além de descoberta de vizinhos e UDP em IPv6 link-local. O runtime de apps em modo usuário,
a API de sockets mediada por capabilities e o acesso remoto ao Aurora
continuam em desenvolvimento.

### Drivers próprios do RDK OS

O RDK OS Desktop usa o microkernel RDK. Os drivers executam sobre o
kernel RV64 e acessam os dispositivos pela ABI de hardware. Linux
pode hospedar a compilação, o QEMU e o protótipo Qt.

| Componente | Alvo inicial | Estado e próximos critérios |
|---|---|---|
| `rdk-pci` | PCIe ECAM do QEMU virt | Barramento raiz e mapeamento de BAR validados pelo xHCI. Faltam pontes PCI, MSI/MSI-X e alocação geral de recursos. |
| `rdk-ethernet` | VirtIO Net MMIO moderno | RX/TX Ethernet validados no convidado. Faltam IRQ, múltiplas filas e backend para NIC física. |
| `rdk-tcp`, `rdk-udp`, `rdk-ip` | Camada de protocolos RDK com smoltcp em Rust | TCP/UDP IPv4, DHCPv4 e UDP/NDP IPv6 link-local validados. Faltam ABI de sockets, DNS e IPv6 global. |
| `rdk-usb` | Controlador PCIe xHCI | Descoberta, BAR0 e leitura de capacidades validados. Faltam reset, anéis de comando/evento, enumeração e transferências USB. |
| `rdk-hid` | Teclado e mouse via VirtIO Input e USB HID | Planejado. Entregar eventos de teclado e mouse ao Aurora, primeiro no QEMU. |
| `rdk-display` | VirtIO GPU no QEMU, serviço de vídeo do RDK | Planejado. Entregar framebuffer com captura reproduzível do convidado. |
| `rdk-hdmi` | Controlador HDMI de hardware RV64 a selecionar | Leitura do bloco-base EDID e decodificação de modos em Rust, validadas por testes. Faltam hot-plug, transporte DDC e programação física do modo numa placa-alvo. |
| `rdk-block` | VirtIO Block, depois NVMe PCIe | Planejado. Validar leitura, escrita e persistência em disco de teste. |
| `rdk-audio` | VirtIO Sound e USB Audio | Planejado. Validar reprodução e captura antes de ligar voz ao MOUS. |
| `rdk-clock`, `rdk-irq` | Timer de máquina e controlador de interrupções do RV64 | Planejado. Substituir polling no idle e entregar interrupções dos dispositivos ao escalonador. |

A ordem inicial do Desktop é concluir USB/HID e a saída gráfica virtual,
validar entrada e apresentação no Aurora e usar uma placa-alvo para HDMI
físico. A prova do xHCI e da rede usa `python3 scripts/test-network.py`.

### Conexão Remota e Administração (rdkctl e Shell)

| Serviço | Porta sugerida | Protocolo / Transporte | Função |
|---------|----------------|------------------------|--------|
| RDK Remote Shell (RSH) | 47001/udp | QUIC + Hybrid PQC | Terminal remoto nativo de baixa latência (alternativa a SSH). |
| RDK Control Plane (rdkctl) | 47002/tcp | gRPC / Cap'n Proto + PQC | Administração remota declarativa, gestão de capabilities e serviços. |
| RDK Aurora Remote Desktop | 47003/udp | Stream do compositor | Acesso gráfico remoto ao `rdk-compositor` (alternativa a RDP/VNC). |
| RDK Out-of-Band / Rescue | 47004/tcp | Serial-over-Network (TLS em contexto legado) | Acesso de emergência ao console UART virtualizado em servidores headless. |

### Plataforma de IA (rdk-ai-gateway e Agentes)

| Serviço | Porta sugerida | Protocolo / Transporte | Função |
|---------|----------------|------------------------|--------|
| RDK AI Gateway API | 47010/tcp | HTTP/3 ou gRPC sobre TLS/PQC conforme política | Endpoint central para prompts, streaming e tool calling. |
| RDK MCP Broker (`rdk-ai-mcp`) | 47011/tcp | JSON-RPC / IPC-over-Net | Barramento para servidores MCP e plugins externos. |
| RDK Local Inference Node | 47012/tcp | Binário / Tensor Stream | Conexão futura com nós locais de GPU (rdk-ai-nvidia / rdk-ai-ollama). |
| RDK Agent Mesh | 47013/udp | QUIC autenticado | Comunicação direta e auditada entre agentes autônomos em rede. |

### Cluster, Armazenamento e Observabilidade (Server)

| Serviço | Porta sugerida | Protocolo / Transporte | Função |
|---------|----------------|------------------------|--------|
| RDK IPC-over-Network | 47020/udp | Mensagens assinadas (ML-DSA) | Extensão transparente do IPC do microkernel entre nós. |
| RDK Secure Storage Sync | 47021/tcp | Bloco/Objeto criptografado | Replicação de volumes/armazenamento seguro. |
| RDK Signed Updates | 47022/tcp | HTTPS / Binário assinado | Distribuição e verificação de atualizações (M006+). |
| RDK Telemetry & Audit | 47023/tcp | Stream estruturado | Logs de auditoria de IA, métricas de kernel e observabilidade. |
| RDK Node Discovery | 47024/udp | Multicast / mDNS assinado | Descoberta de nós RDK na rede local. |

### Boas práticas (propostas)

- Evitar portas abaixo de 1024 para daemons em user space.
- Priorizar QUIC/UDP para shell e desktop remoto (menor latência, migração de conexão).
- Documentar formalmente em `docs/NETWORK_PORTS.md` e integrar políticas de firewall deny-by-default com regras semânticas.

---

## 2. Entregas validadas e estado dos marcos

| Marco | Nome | Status | Descrição |
|-------|------|--------|-----------|
| M001 | Boot Verificável | ✅ Concluído | Binário RV64 que inicializa em QEMU virt, escreve na UART, autoteste de BSS e dado mutável, marcador `RDK:BOOT:OK` |
| M002 | rdkctl diagnose boot | ✅ Concluído | CLI no Linux hospedeiro que lê log serial, classifica estado do boot, provedor mock determinístico |
| M003 | Memória e Isolamento | ✅ Concluído | Bump allocator de páginas físicas, estruturas Sv39 (PGD/PMD/PTE), espaço de endereçamento |
| M004 | Processos e Troca de Contexto | ✅ Concluído | PCB, alocação de PID, trap vector M-mode, init em modo U, syscall `write/exit` funcionando |
| M005 | Serviços Isolados e Falhas | ✅ Concluído | IPC com fila, isolamento PMP, delegação/revogação atenuada, backoff monotônico exponencial e init supervisionando dois serviços com restart independente validados em QEMU RV64. Espera/wake de IPC e interrupções avançadas seguem em M006. |
| M006 | Regressão e Conclusão | 🔄 Em andamento | QEMU RV64 valida ELF em firmware isolado e U-mode, IPC, CLINT, [repouso e reciclagem de memória](docs/evidence/cpu-memory.md), rede sob carga, IRQ PLIC de VirtIO Block/Net e recuperação de armazenamento. Oito boots locais provaram a matriz de recuperação seguida por IRQ de uma operação runtime ativa e poll adiado. Dez ciclos de recuperação após OOM passaram em um boot. Sob spin stress, o polling adaptativo passou 1.024/1.024 respostas, p95 de 267,65 ms. O soak UDP de 300 s recebeu 870.993 respostas e 610.128.729 bytes, com 1.024/1.024 respostas concorrentes; 74,08% foi a CPU do processo QEMU no host, não CPU guest. A primeira IRQ de rede antecipa o timer; duas amostras mediram 2,40 ms e 3,78 ms até o poll adiado. Uma PoC executou 1.024 leituras IPC em cada um de dois guests, verificou contrapressão, flush, conteúdo no host e leitura após reinício; CI aprovada no run `50087593153`. A descoberta FDT encontrou o PLIC e oito nós VirtIO no QEMU virt. Pendem API wait/wake U-mode, caracterização da latência, W^X do kernel com Smepmp, tempestade/espúria, hotplug/SMP, suporte a outros controladores, soak de horas e homologação PVE. A versão QEMU disponível não expõe Smepmp no modelo do projeto, conforme [análise](docs/evidence/m006-smepmp-feasibility.md). Ver [evidência do soak IPC de armazenamento](docs/evidence/m006-storage-ipc-soak.md), [evidência de IRQ de rede](docs/evidence/m006-net-irq-event-poll.md), [evidência de soak de rede](docs/evidence/m006-network-soak-300s.md) e [evidência de recuperação com IRQ](docs/evidence/m006-storage-recovery-irq.md). |
| M007 | AI Core e AI Gateway | 🔄 Em andamento | Implementando adaptadores REST OpenAI/Anthropic/Gemini/Ollama com key management, model registry, routing e streaming. Crates rdk-ai-core 0.2.0, rdk-ai-gateway 0.2.0 e rdk-ai-ollama 0.1.0 compilam com schema unificado. |

### Arquivos Criados / Estado Atual (M1-M5 parcial)

```
rdk-os/
├── Cargo.toml                 # Workspace Cargo (kernel + rdkctl)
├── rust-toolchain.toml        # Rust estável + target riscv64gc-unknown-none-elf
├── .gitignore                 # Ignora build artifacts e credenciais
├── .env.example               # Exemplo de credenciais (sem valores reais)
├── README.md                  # Especificação do produto e documentação
├── ROADMAP.md                 # Roadmap e status
├── AGENTS.md                  # Memória técnica operacional para agentes
├── fix.md                     # Registro de erros e correções
├── LICENSE                    # MIT License
├── build.sh                   # Script de compilação do kernel
├── run-qemu.sh                # Script para iniciar QEMU
├── test-boot.sh               # Teste automatizado de boot
├── .github/workflows/boot.yml # CI: build + boot test no QEMU
├── kernel/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── .cargo/config.toml
│   └── src/
│       ├── main.rs      # Boot, trap handler, syscalls, selftests M5
│       ├── start.S      # Entrada M-mode + trap_vector + context_restore
│       ├── uart.rs      # UART 16550
│       ├── mem.rs       # Bump allocator físico
│       ├── paging.rs    # Sv39
│       ├── proc.rs      # PCB, TrapFrame, handles/capabilities
│       ├── ipc.rs       # Endpoints IPC + mailbox + validação de direitos
│       ├── init.S       # Init de usuário (assembly)
│       ├── user_mem.rs  # Isolamento PMP por processo
│       └── linker.x     # Linker script (load 0x80000000 para QEMU raw -kernel)
└── rdkctl/
    ├── Cargo.toml
    ├── src/ (lib.rs, main.rs, events.rs, diagnose.rs, provider.rs)
    └── tests/integration.rs
```

---

## 3. Próximos Marcos

| Marco | Nome | Status | Descrição Estimada |
|-------|------|--------|-------------------|
| M005 | Serviços Isolados e Falhas | ✅ Concluído | Init userspace permanece ativo, autoriza restarts com backoff monotônico e supervisiona dois serviços com orçamentos independentes. Capabilities atenuadas, uso e revogação provados em U-mode. |
| M006 | Regressão e Conclusão | 🔄 Em andamento | QEMU RV64 valida ELF em firmware isolado e U-mode, IPC, CLINT, [repouso e reciclagem de memória](docs/evidence/cpu-memory.md), rede sob carga, IRQ PLIC de VirtIO Block/Net e recuperação de armazenamento. A prova de memória inclui dez ciclos de recuperação após OOM. RX de rede usa 128 descritores; polling adaptativo passou 1.024/1.024 respostas sob spin stress, com p95 de 267,65 ms. O soak UDP de 300 s recebeu 870.993 respostas e 610.128.729 bytes, sem perdas nos 1.024 datagramas concorrentes. A CPU de 74,08% refere-se ao processo QEMU no host. A primeira IRQ de rede antecipa o timer; duas amostras mediram 2,40 ms e 3,78 ms até o poll adiado. Uma PoC executou 1.024 leituras IPC em cada um de dois guests, verificou contrapressão, flush, conteúdo no host e leitura após reinício; CI aprovada no run `50087593153`. Oito boots provaram matriz de recuperação seguida por IRQ de operação runtime ativa e poll adiado. A descoberta FDT e o roteamento de IRQs funcionam no perfil QEMU virt. Ainda pendem API wait/wake U-mode, caracterização da latência, W^X do kernel com Smepmp, tempestade/espúria, hotplug/SMP, outros controladores, soak de horas e homologação PVE. A versão QEMU disponível não expõe Smepmp no modelo do projeto, conforme [análise](docs/evidence/m006-smepmp-feasibility.md). Ver [evidência do soak IPC de armazenamento](docs/evidence/m006-storage-ipc-soak.md), [evidência de IRQ de rede](docs/evidence/m006-net-irq-event-poll.md) e [evidência de soak](docs/evidence/m006-network-soak-300s.md). |
| M007 | AI Core e AI Gateway | 🔄 Em andamento | Implementando adaptadores REST OpenAI/Anthropic/Gemini/Ollama com key management, model registry, routing e streaming. Crates rdk-ai-core 0.2.0, rdk-ai-gateway 0.2.0 e rdk-ai-ollama 0.1.0 compilam com schema unificado. |
| M008 | OpenAI e Anthropic Providers | ⏳ Pendente | Adaptadores reais com credenciais em .env |
| M009 | AI Security, Policy and Tool Broker | ⏳ Pendente | Capacidades, políticas, autorização de ferramentas |
| M010 | MCP e Plugin System | ⏳ Pendente | Sistema de plugins, Model Context Protocol |
| M011 | RDK Server Edition | ⏳ Pendente | Edição Server completa, serviços isolados |
| M012 | Graphics Foundation and Compositor | 🔄 Em andamento | Drivers de base PCIe/xHCI em validação local. Saída gráfica, eventos HID e compositor do convidado pendentes. |
| M013 | RDK Aurora Desktop | 🔄 Em andamento | Aurora no host com Visão geral, dock e overlay MOUS. A prova automatizada exibe boot e contadores de IPC de um QEMU RV64 pela ponte Qt/Rust e captura o desktop no host. Renderização e entrada no guest seguem pendentes. Ver `docs/qa.md`. |
| M014 | RDK Assistant | 🔄 Em andamento | Overlay e sessão Rust do MOUS validados no host para consulta ao snapshot do kernel. Áudio nativo, permissões por serviço e fluxo completo de voz pendentes. Ver `MOUS.md`. |
| M015 | RDK OS Autonomous | 🔄 Em andamento | Implementando integração de provedores de IA (OpenAI/Anthropic/Gemini/NVIDIA/Ollama) com validação de chaves .env, policy engine com 3 regras, tool broker com fluxo evaluate→execute→register, execution supervisor pipeline. Suporte nativo a Ollama no RDK OS (serviço integrado ou compilado para RISC-V). Infraestrutura de 5 provedores compilando (rdk-ai-core, rdk-ai-gateway, rdk-ai-ollama). QA: policy engine 3 regras, tool broker flow, evidência em qa_report.md. |
| M015 | System Integration and Security Audit | ⏳ Pendente | Integração completa, auditoria de segurança |

---

## 4. Detalhamento por Marco

### Marco 5: Serviços Isolados e Falhas

**Objetivo:** Provar que serviços em espaço de usuário podem ser supervisionados pelo init, com IPC seguro e recuperação de falhas.

**Tarefas:**
- [x] Implementar endpoints IPC com handles e direitos explícitos (base kernel)
- [x] Implementar validação de direitos em cada operação IPC (gate no syscall send/recv)
- [x] Provar caminho de acesso negado por capability (selftest kernel: `RDK:M5:CAP:DENY:OK`)
- [x] Implementar mailbox IPC kernel-side (send/recv) com selftest (`RDK:M5:IPC:OK`)
- [x] Expor syscalls mínimas `endpoint_create/send/recv` (M-mode trap handler)
- [x] Validar limites de buffer/ponteiro de usuário antes de acessar memória nas syscalls
- [x] Identidade do remetente vem do kernel (`current_pid`) no envio IPC
- [x] Provar cliente+serviço nativos em modo usuário com ping/pong real via syscall (`RDK:USER:CLI:SEND/ PONG`, `RDK:USER:SVC:RECV/SEND`)
- [x] Provar negação explícita sem direito exigido em fluxo usuário real (`RDK:USER:CLI:DENY:OK`)
- [x] Scheduler round-robin mínimo (yield/exit) para múltiplos processos usuário
- [x] Capacidade IPC por endpoint com contrapressão, FIFO e wrap-around em QEMU (`RDK:M5:IPC:QUEUE:OK`)
- [x] Init recebe evento de fault por IPC e decide uma tentativa de restart por syscall autorizada; kernel restaura novo PID, imagem e handles, e o cliente completa ping/pong (`RDK:INIT:SUPERVISED_RESTART:OK`)
- [x] Atribuir PIDs monotônicos quando slots de processo são reutilizados e verificar em ciclos de lifecycle
- [x] Manter o init supervisor ativo após a recuperação e aguardando novos eventos IPC (`RDK:INIT:SUPERVISOR:READY`; `test-boot.sh` confirma que o PID do init não encerrou)
- [x] Aplicar orçamento configurável de restarts por serviço e reportar exaustão ao init sem reinício ilimitado (`RDK:INIT:SERVICE:RESTARTS_EXHAUSTED`)
- [x] Aplicar backoff exponencial medido com `rdtime`, limitado a 64x a base; init cede a CPU enquanto aguarda o prazo (`RDK:INIT:SERVICE:BACKOFF:WAIT`)
- [x] Supervisionar dois serviços simultaneamente, com limites independentes (um e dois restarts), PIDs/endpoints isolados e exaustão reportada sem loop ilimitado
- [x] Implementar syscalls de delegação/revogação; restringir concessões a subconjunto de direitos de dados e impedir delegação transitiva
- [x] Testar em U-mode concessão autorizada, falta de direito, tentativa de ampliar direitos, uso real do handle e negação após revogação (`RDK:USER:CLI:CAP:USE:OK`, `RDK:USER:CLI:CAP:REVOKED:OK`)
- [x] Testar encerramento do proprietário durante comunicação pendente, drenagem da mensagem e coleta do endpoint sem handles
- [x] Validar backoff temporal com relógio monotônico e supervisão simultânea de dois serviços; teste Rust prova os fatores 1x/2x/4x e o teto 64x
- [x] Testar PID acima de `u32`, handle fonte inexistente, capability sem direitos administrativos, escalada de direitos e handle revogado em chamadas U-mode

**Progresso real (2026-12-10):**
- Kernel cria endpoint/handle para o processo init e valida direitos (`RDK:M5:CAP:OK`).
- Ring buffer IPC kernel-side funcionando com capacidade individual, contrapressão, FIFO e wrap-around (`RDK:M5:IPC:QUEUE:OK`); gates de capability validados (`RDK:M5:CAP:DENY:OK`).
- Syscalls `endpoint_create/send/recv` adicionadas no trap handler (M-mode), com validação de limites de buffer/ponteiro usuário e remetente definido pelo kernel.
- Fluxo QEMU com init, probes, `rdk-svc` e `rdk-cli`: init recebe falha do serviço em endpoint IPC, cliente não-supervisor tem restart negado, init autoriza a recuperação, recebe PID novo e o cliente conclui ping/pong.
- `test-boot.sh` fortalecido: exige boot/init persistente, falha em trap/FAIL/BAD e valida ordem de isolamento PMP, recuperação autorizada e IPC real.
- Bug crítico de load address/jump table corrigido (link em `0x80000000` para QEMU raw `-kernel`). Ver `fix.md`.
- Backoff de restart usa `rdtime`, inicia em 100.000 ticks (10 ms no QEMU virt a 10 MHz), dobra a cada tentativa e limita o expoente a seis. A syscall 13 retorna um estado de espera até o prazo; o init usa `yield` entre verificações. O segundo serviço em QEMU executa tentativas 1 e 2 e termina por exaustão.
- Dois serviços distintos compartilham o endpoint de eventos do init com fila de quatro slots. A CI local de boot verifica três restarts no total, dois eventos de exaustão e a continuidade do init.
- Syscalls 14/15 implementam delegação e revogação direta: direitos atenuados, sem `Delegate`/`Revoke` herdados, revogação das cópias diretas e limpeza das concessões quando o concedente encerra. QEMU prova o cliente usando e depois perdendo a capability. Também são negados PID fora de faixa, handle inexistente, escalada de direitos e revogação sem direito. Ver `docs/capabilities.md` e `docs/abi.md`.
- Syscall `endpoint_create` recebe capacidade em `a3` (zero usa fila unitária); filas limitadas a quatro slots por endpoint e verificadas em QEMU.
- Syscall `service_restart` (`a7=13`) exige o PID supervisor registrado e um fault pendente; pedido de outro processo é negado. O evento IPC tem 8 bytes (`kind`, PID), ambos little-endian: kind 1 é fault recuperável; kind 2 sinaliza orçamento esgotado. `test-boot.sh` valida backoff, budgets independentes de um e dois restarts, novos PIDs e exaustão sem restart em loop.
- A regressão de rede também passou após as mudanças do scheduler: DHCPv4, TCP/UDP IPv4, NDP/UDP IPv6, PCIe/xHCI (`RDK:NET:TEST:OK`).
- M005 fechado após `./build.sh`, `./test-boot.sh 20`, `cargo test --locked -p rdk-kernel`, testes do workspace e `scripts/test-network.py` passarem localmente. Backlog de interrupções/preempção, páginas dinâmicas e homologação PVE continua aberto.
- Base de M6 disponível com CI, teste de boot e documentação de ABI e memória. A homologação do kernel segue pendente.
- Avanço para M7: AI Core e AI Gateway com adaptadores OpenAI/Anthropic reais.

**Critério de Aceite:**
- Init supervisiona dois serviços em espaço de usuário
- Cliente consegue consultar serviço por IPC
- Chamada sem capacidade é recusada
- Falha de serviço permite reinicialização automática

**Arquivos a criar/modificar:**
- `kernel/src/ipc.rs` - Endpoints IPC, handles, direitos
- `kernel/src/service.rs` - Supervisão de serviços
- `kernel/src/init.rs` - Processo init supervisor

---

### Validação do kernel antes do Desktop

- [x] Restringir buffers de syscalls à região física do processo corrente.
- [x] Reconfigurar PMP na troca de contexto e provar que uma exceção de
  acesso em U-mode é contida enquanto os outros processos continuam.
- [x] Separar imagem RX da stack RW, com intervalo inacessível entre elas,
  e verificar falhas de escrita em código e execução na stack.
- [x] Limpar slots físicos fixos na saída, liberar handles e reciclar
  endpoints após a última referência. Testar drenagem de mensagens e
  reciclagem acima da capacidade das tabelas.
- [x] Validar crescimento e redução de arena limitada de heap em U-mode,
  incluindo zeragem, limite, revogação PMP e heap não executável. PoC QEMU
  documentada em [process-heap](docs/evidence/process-heap.md).
- [x] [Reciclar memória física no QEMU RV64](docs/evidence/cpu-memory.md).
  Dois serviços, dois clientes e a tarefa de preempção recebem blocos de
  16 páginas. Saída e falha devolvem os blocos zerados. Tabelas Sv39
  inativas devolvem páginas individuais.
- [ ] Validar esgotamento físico no reinício de serviços em U-mode,
  fragmentação prolongada e devolução granular durante a vida do processo.
  Ver [#10](https://github.com/rsdenck/rdk-os/issues/10).
- [x] No autoteste OOM do guest, liberar 15 páginas de um bloco alinhado de
  16 páginas e manter uma página ocupada. O supervisor nega o restart apesar
  das páginas livres, depois recupera o serviço quando o bloco contíguo volta.
  Ver [prova QEMU](docs/evidence/m006-memory-fragmentation.md).
- [x] Estender a fragmentação guest a dois serviços com reinícios pendentes
  simultâneos. QEMU prova OOM, ausência de bloco contíguo de 64 KiB e
  recuperação independente dos dois serviços em quatro boots. Ver
  [evidência multi serviço](docs/evidence/m006-memory-fragmentation/multi-service/).
- [x] Repetir dez vezes no mesmo boot QEMU a exaustão real do guest,
  fragmentação, adiamento de dois reinícios, recuperação independente e
  devolução integral das páginas. O harness exige cada marcador ordenado.
  Ver [evidência do ciclo repetido](docs/evidence/m006-memory-fragmentation/soak10.md).
- [x] Repetir cem vezes no mesmo boot QEMU a mesma sequência de recuperação.
  O build normal e o boot de regressão também passaram. Ver
  [evidência de cem ciclos](docs/evidence/m006-memory-fragmentation/soak100.md).
- [x] Repetir 500 ciclos OOM no guest QEMU com duas entradas de serviço,
  fragmentação, adiamento, recuperação e assert de reclaim integral por ciclo.
  Duração 88,79 s e CPU QEMU no host 99,63%. Ver
  [evidência de 500 ciclos](docs/evidence/m006-memory-fragmentation/soak500/).
- [ ] Executar soak prolongado de pressão e fragmentação durante operação
  contínua de vários serviços, medindo CPU, páginas livres e recuperação.
  Os 500 ciclos são recuperação sequencial no kernel e não simulam serviços de
  produto concorrentes. O critério continua aberto.
- [x] Exercitar 128 ciclos de pressão, fragmentação, exaustão e recuperação
  em pool reduzido do alocador. O teste host valida que nenhum bloco fica
  reservado após cada ciclo. Isso não substitui OOM real no guest.
- [x] Preservar o registro e o orçamento de reinício se a alocação do
  processo substituto falhar. O supervisor recebe adiamento com backoff.
  Teste unitário e [OOM real em QEMU](docs/evidence/m006-combined.md)
  validam exaustão, adiamento, liberação e reinício.
- [x] Validar delegação e revogação de capabilities e reinício de serviço
  sob supervisão do init (QEMU RV64; ver issues #11 e #12).
- [x] Validar interrupção CLINT e preempção round-robin de tarefa U-mode
  sem yield em QEMU (`RDK:M006:TIMER:PREEMPT:OK`).
- [x] Implementar bloqueio/wake de `IPC_RECV`; testar seleção por endpoint,
  wake por mensagem, wake no fechamento e progresso do supervisor em QEMU.
- [x] Validar DHCPv4, TCP/UDP IPv4, NDP/UDP IPv6 e xHCI com uma tarefa U-mode
  sem yield ativa; polling VirtIO limitado é acionado pelo timer.
- [x] Executar soak QEMU de UDP por 300 segundos com RTT observado e 10.000
  leituras IPC de armazenamento por guest. Registrar contrapressão, CPU do
  processo QEMU no host e páginas livres após o workload. A CPU registrada não
  é CPU guest. Ver [soak de rede](docs/evidence/m006-network-soak-300s.md) e
  [soak de armazenamento](docs/evidence/m006-storage-ipc-soak-10000.md).
- [ ] Medir tráfego sustentado, latência e interrupções de rede e armazenamento
  sob carga preemptiva; homologar também o driver de armazenamento.
- [x] Medir carga de rede por 30 segundos em QEMU RV64, incluindo quatro
  sessões TCP paralelas e conferir os dados recebidos. Ver
  [prova de carga](docs/evidence/network-soak-30s.md). A prova serializada
  não mede saturação nem perda sob concorrência UDP.
- [x] Eliminar perdas na carga UDP concorrente controlada: fila de aplicação
  aumentada para 64 pacotes, com quatro emissores recebendo 128/128 respostas,
  inclusive sob a tarefa spin-stress. Ver
  [evidência](docs/evidence/network-queue64.md) e issue #13.
- [ ] Continuar reduzindo o RTT p95 da carga concorrente, observado em
  9.538 ms após desacoplar a fila UDP. O polling adaptativo de 500
  microssegundos, limitado a 2.048 ticks consecutivos sem IRQ reconhecida, passou
  1.024/1.024 respostas sob spin stress e reduziu o p95 para 268,66 ms.
  No build normal passou 1.024/1.024 com p95 de 258,66 ms. Ainda faltam atingir
  uma meta explícita de latência e executar soak prolongado. Ver
  [evidência do polling adaptativo](docs/evidence/network-adaptive-poll.md),
  [instrumentação de saturação](docs/evidence/network-saturation.md) e
  [comparação de latência](docs/evidence/network-latency.md).
  Tentativas de egress repetido e de controle por progresso causaram panic em
  smoltcp e foram removidas; os logs estão na evidência do polling adaptativo.
- [x] Injetar conclusão VirtIO Block com comprimento inválido. O buffer DMA
  não é reutilizado antes do reset e uma leitura seguinte passa. Ver
  [evidência](docs/evidence/m006-combined.md).
- [ ] Executar a suíte e um ciclo de boot, operação, reinício e parada
  em uma instância de homologação dedicada no PVE. O convidado usa
  QEMU RV64. A etapa gráfica segue os marcos M012 e M013.

### Portabilidade e cobertura funcional do kernel

A meta é cobrir os cenários de uso do Alpine Linux relevantes para
Desktop, estação de trabalho e servidor leve com o microkernel
independente do RDK. Alpine é a referência do sistema completo.
O kernel RDK fornece isolamento, recursos e drivers. O espaço de
usuário fornece init, ferramentas, runtime, empacotamento e serviços.
Compatibilidade binária com aplicações Linux é uma frente opcional,
com cobertura medida por aplicação e syscall.

| Frente | Funcionalidade planejada | Evidência de entrega |
|---|---|---|
| Arquiteturas e boot | Manter RV64 e portar para x86-64, com uma base comum para Intel 64 e AMD64. Definir a interface entre o núcleo compartilhado e o código de boot, memória, interrupções e troca de contexto de cada CPU. | QEMU RV64 com o boot atual e QEMU q35 com UEFI no x86-64. A mesma suíte valida boot, init, isolamento e IPC nos dois alvos. |
| x86-64 Intel e AMD | Receber o mapa de memória de UEFI, configurar paginação, exceções e APIC, identificar recursos por CPUID e iniciar processos em ring 3. Adicionar SMP e salvar contexto estendido conforme os recursos detectados. | Boot, IPC, proteção e preempção em emulação. Homologação separada em pelo menos uma máquina Intel e uma AMD, com modelo, firmware e configuração registrados. |
| Processos e segurança | Loader ELF, memória virtual por processo, preempção, temporizadores, quotas e capabilities para IPC e dispositivos. Supervisão de serviços, recuperação de recursos e trilha de auditoria. | Aplicações Rust independentes carregadas no boot. Testes de uso autorizado, negação, contenção, reinício e exaustão de recursos sem corromper outros processos. |
| Armazenamento e instalação | VirtIO Block e NVMe, VFS e RDKFS próprio em Rust, instalação em disco, atualização assinada e recuperação de versão. | Instalação e boot do disco virtual. Testes de escrita, perda de energia simulada, reinício e rollback. |
| Rede e serviços | Sockets TCP/UDP para apps, IPv4/IPv6, DNS, roteamento e firewall com políticas explícitas. | Aplicativos em modo usuário fazem consultas DNS e trocam dados IPv4/IPv6. Testes medem recuperação sob perda e comportamento sob carga. |
| Periféricos e energia | USB/xHCI e HID, vídeo, áudio, relógio, sensores e gerenciamento de energia conforme a plataforma. ACPI em x86-64 e descrição de hardware apropriada em RV64. | Entradas e saídas funcionais nas configurações homologadas. Compatibilidade publicada por dispositivo e revisão de firmware. |
| Operação e distribuição | Init supervisor, shell, ferramentas de diagnóstico, SDK, pacotes assinados, atualização e recuperação. | Fluxo completo de instalar, configurar rede, iniciar um serviço, atualizá-lo, coletar diagnóstico e restaurar a versão anterior. |

**Ordem de entrega**

1. Completar os critérios RV64. Homologação no PVE atual exige distinguir:
   QEMU RV64 dentro de VM dedicada (emulação aninhada), ou boot de VM nativa
   após port x86-64. Não bloquear o port x86-64 esperando boot RV64 nativo no
   gerenciador que não oferece essa arquitetura.
2. Estabilizar as interfaces independentes de arquitetura e adicionar o
   boot x86-64 no CI. Ampliar a suíte do x86-64 até cobrir processos,
   memória, IPC, rede e armazenamento.
3. Homologar x86-64 em Intel e AMD. Registrar diferenças de plataforma,
   limitações de drivers e resultados por configuração.
4. Validar o Aurora sobre o kernel e os drivers homologados nos
   marcos M012 e M013.

**Como medir a meta de melhoria**

Publicar uma comparação reproduzível com Alpine em cargas equivalentes.
Fixar a versão de referência, a configuração do convidado e os recursos
de CPU, memória, disco e rede. Quando houver benchmarks físicos, usar o
mesmo hardware para ambas as medições. Registrar tempo até o primeiro
serviço pronto, memória em repouso, latência de IPC e I/O, vazão de rede
e tempo de recuperação de serviço. Publicar resultados, regressões e
recursos ainda ausentes. Declarar vantagem apenas para a carga e a
métrica em que ela for demonstrada.

### Marco 6: Regressão e Conclusão

**Objetivo:** Fechar a fundação do kernel conforme os portões da seção 7; automatizar as provas de memória, execução, I/O, isolamento e recuperação.

**Tarefas:**
- [x] GitHub Actions automatizado para testes Rust, build, pacote, QEMU e Aurora host
- [x] Capturar UART e preservar logs em caso de falha
- [x] Documentar boot, ABI, mapa de memória, syscalls e capabilities
- [x] Validar boot completo com init rodando
- [x] Validar escalonamento de processos e IPC autorizado/negado
- [x] Validar contenção, uma recuperação e exaustão do orçamento de restart
- [x] Validar preempção CLINT de tarefa U-mode sem yield em QEMU RV64
- [x] [Medir repouso e recuperação de memória](docs/evidence/cpu-memory.md).
  No boot comum a tarefa de prova termina após a preempção. A CI exige
  timer ativo, CPU do QEMU abaixo do limite de regressão e zero páginas
  dinâmicas após a saída dos cinco processos. A carga contínua usa
  `RDK_SPIN_STRESS=1`.
- [x] Separar LOAD ELF RX, R e RW, rejeitar segmento RWX no build, zerar BSS antes do uso da stack e testar boot raw/ELF em QEMU
- [x] [Validar permissões ELF efetivas](docs/evidence/elf-permissions.md) em QEMU RV64. Firmware isolado aplica os flags do kernel empacotado em M-mode. O kernel aplica RX/R/RW em cinco processos ELF de teste em U-mode.
- [ ] [Manter proteção da própria imagem do kernel](https://github.com/rsdenck/rdk-os/issues/24) durante o boot normal e a execução de processos. O firmware de prova termina antes de iniciar o sistema.

**Critério de Entrega:**
- Cumprir integralmente o portão M006 da seção 7, incluindo armazenamento e recuperação de memória
- Build limpo inicia em QEMU RV64
- Init roda em modo usuário
- Dois processos escalonam
- IPC autorizado e recusado demonstrados
- Falha de serviço contida e recuperada
- Teste automatizado comprova cada etapa

**Arquivos a criar/modificar:**
- `.github/workflows/full-test.yml` - CI completa
- `docs/boot.md` - Documentação de boot
- `docs/abi.md` - Documentação da ABI de syscalls
- `docs/memory-map.md` - Mapa de memória
- `docs/capabilities.md` - Documentação de capacidades

---

### Marco 7: AI Core e AI Gateway

**Objetivo:** Implementar o núcleo da plataforma de IA com provedores reais.

**Tarefas:**
- [ ] Implementar rdk-ai-core (núcleo de IA)
- [ ] Implementar rdk-ai-gateway (serviço central)
- [ ] Implementar adaptador OpenAI (rdk-ai-openai)
- [ ] Implementar adaptador Anthropic (rdk-ai-anthropic)
- [ ] Implementar model discovery e registry
- [ ] Implementar model routing e fallback
- [ ] Implementar request/response normalization
- [ ] Implementar streaming de respostas
- [ ] Implementar session management
- [ ] Implementar context management

**Contratos de Provedor:**
- Entrada: eventos estruturados (texto, imagem, áudio)
- Saída: explicação normalizada
- Contratos independentes do transporte

**Credenciais:**
- `OPENAI_API_KEY` em `.env` (não versionado)
- `ANTHROPIC_API_KEY` em `.env` (não versionado)
- Criptografar credenciais em repouso

**Critério de Entrega:**
- Gateway consegue rotear para OpenAI e Anthropic
- Fallback entre provedores funciona
- Resposta normalizada independentemente do provedor

**Arquivos a criar:**
- `rdk-ai-core/`
- `rdk-ai-gateway/`
- `rdk-ai-openai/`
- `rdk-ai-anthropic/`

---

### Marco 8: OpenAI e Anthropic Providers

**Objetivo:** Implementar adaptadores reais para os principais provedores de IA.

**Tarefas:**
- [ ] Implementar rdk-ai-openai (requisições REST para OpenAI API)
- [ ] Implementar rdk-ai-anthropic (requisições REST para Anthropic API)
- [ ] Implementar model discovery para cada provedor
- [ ] Implementar rate limiting por provedor
- [ ] Implementar usage accounting
- [ ] Implementar audit de operações de IA

**Configuração:**
```ini
# .env (não versionado)
OPENAI_API_KEY=sk-proj-...
ANTHROPIC_API_KEY=sk-ant-...
RDK_AI_PROVIDER=openai  # ou anthropic
```

**Critério de Entrega:**
- Gateway consegue chamar OpenAI e Anthropic
- Credenciais nunca versionadas
- Log de auditoria de todas as chamadas

---

### Marco 9: AI Security, Policy and Tool Broker

**Objetivo:** Implementar segurança de IA, políticas e broker de ferramentas.

**Tarefas:**
- [ ] Implementar identity service (identidade de aplicações)
- [ ] Implementar policy service (autorização de operações)
- [ ] Implementar tool broker (execução de operações autorizadas)
- [ ] Implementar capability-based tool authorization
- [ ] Implementar explicit approval for privileged actions
- [ ] Implementar sandboxed plugin execution
- [ ] Implementar configurable data classification
- [ ] Implementar usage quotas and rate limits

**Critério de Entrega:**
- Aplicação não pode acessar operação sem capacidade
- Ação privilegiada requer aprovação explícita
- Plugin executado em sandbox
- Quotas e rate limits funcionam

---

### Marco 10: MCP e Plugin System

**Objetivo:** Implementar sistema de plugins e MCP (Model Context Protocol).

**Tarefas:**
- [ ] Implementar sistema de plugins isolado
- [ ] Implementar MCP client/servidor
- [ ] Implementar plugin discovery e registry
- [ ] Implementar sandboxed plugin execution
- [ ] Implementar plugin capability negotiation

**Critério de Entrega:**
- Plugin pode ser carregado e executado isoladamente
- Plugin não tem acesso irrestrito ao sistema
- MCP permite comunicação entre aplicações e provedores de IA

---

### Marco 11: RDK Server Edition

**Objetivo:** Edição Server completa para infraestrutura.

**Tarefas:**
- [ ] Implementar serviços de infraestrutura (rede, storage, cluster)
- [ ] Implementar remote administration
- [ ] Implementar workload management
- [ ] Implementar security and observability
- [ ] Implementar AI Gateway hosting

**Critério de Entrega:**
- Edição Server pode ser implantada em infraestrutura
- Serviços de infraestrutura funcionam isoladamente
- AI Gateway pode ser hospedado na edição Server

---

### Marco 12: Graphics Foundation and Compositor

**Objetivo:** Fundação gráfica e compositor para edição Desktop.

**Tarefas:**
- [ ] Definir graphics backend e rendering technology
- [ ] Implementar rdk-compositor
- [ ] Implementar rdk-shell
- [ ] Implementar rdk-launcher
- [ ] Implementar rdk-dock
- [ ] Implementar rdk-panel

**Decisão Visual (RDK Aurora):**
- **Laranja DENCK #FF6A00:** Acento principal (ver `img/rdk_logo_unica.webp`)
- **Violeta Aurora #A99BFF:** Integração de IA (ver `img/rdk-os-azul.webp`)
- **Vidro fumê espelhado:** Dock e painéis com transparência (ver `img/rdk-os-sem-logo.png`)
- **Ciano #61D9E8:** Acento visual (ver `img/rdk-os.webp`)

**Critério de Entrega:**
- Compositor funcional
- Janelas podem ser criadas e gerenciadas
- Dock e painéis com visual RDK Aurora

---

### Marco 13: RDK Aurora Desktop

**Objetivo:** Ambiente desktop completo com identidade visual RDK Aurora.

**Tarefas:**
- [ ] Implementar rdk-launcher
- [ ] Implementar rdk-control-center
- [ ] Implementar rdk-settings
- [ ] Implementar rdk-window-manager
- [ ] Implementar rdk-theme-engine
- [ ] Implementar rdk-ui-kit
- [ ] Implementar rdk-ai-desktop

**Componentes Desktop:**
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

**Critério de Entrega:**
- Desktop gráfico funcional
- Aplicações podem ser iniciadas e gerenciadas
- Integração com RDK AI Desktop
- Visual identity completa (cores, tipografia, componentes)

---

### Marco 14: MOUS no RDK Aurora

A interface de voz usa uma esfera única em Qt Quick e um serviço de
sessão em Rust. A [diretriz do MOUS](MOUS.md) define estados, confirmação,
contexto de voz e critérios de integração nativa. O [backlog do MOUS](ISSUES.md#mous-no-aurora) acompanha as dependências.

| Entrega | Situação |
|---|---|
| Overlay, atalho, cancelamento e movimento reduzido | Implementados no host Qt. A esfera acompanha o painel ativo e pode ficar fixada no canto pela sessão. |
| Sessão Rust, consulta ao snapshot do kernel e continuação sobre rede | Implementadas no host. A prova usa adaptadores controlados e aceita a UART do QEMU como fonte dos dados. |
| Captura, reconhecimento local, palavra-chave, síntese e reprodução na sessão nativa | Pendentes. O host tem contratos para adaptadores e saída opcional via eSpeak NG. Falta integrar `rdk-audio` e medir os níveis de áudio efetivamente capturado e reproduzido. |
| Telemetria de CPU e memória | O monitor já abre no host. Medições do convidado dependem do [issue #20](https://github.com/rsdenck/rdk-os/issues/20). |
| Navegador, e-mail, arquivos, planilhas e gerenciador de serviços | Pendentes dos contratos autorizados do RDK OS. |
| Inicialização do MOUS na imagem padrão do Aurora | Pendente da sessão no guest, do runtime gráfico e do carregamento de serviços Rust em modo usuário. |

### Marco 15: System Integration and Security Audit

**Objetivo:** Integração completa e auditoria de segurança.

**Tarefas:**
- [ ] Integração completa de todos os componentes
- [ ] Auditoria de segurança completa
- [ ] Teste de penetração
- [ ] Documentação final
- ****_release_ da versão 1.0.0**

**Critério de Entrega:**
- Sistema operacional completo e funcional
- Auditoria de segurança aprovada
- Documentação completa
- Release 1.0.0

---

## 5. Critérios de Entrega

### Regra obrigatória de evidências e prova de conceito

Esta regra se aplica a **todos os marcos existentes e futuros**, suas tarefas e
subentregas, incluindo revisão dos marcos historicamente concluídos. Nenhuma
etapa pode ser declarada concluída apenas por código escrito, compilação,
checklist, imagem ilustrativa ou CI verde.

Para concluir qualquer etapa, registrar no repositório:

1. Escopo e critérios de aceite observáveis, com dependências explícitas.
2. Prova de conceito funcional integrada: executar o fluxo real de ponta a ponta
   no ambiente exigido pelo marco e observar o efeito no serviço responsável.
3. Commit completo testado, data, comandos reproduzíveis, configuração da
   plataforma, versões e identificação dos artefatos utilizados.
4. Resultado esperado e observado para cada critério; links para logs, testes,
   artefatos de CI e capturas quando pertinentes. Evidências devem ser
   preservadas; artefato expirado exige restauração ou nova validação.
5. Casos de falha, negação de autorização, limites e recuperação aplicáveis ao
   recurso. Justificar explicitamente qualquer caso não aplicável.
6. Limitações, regressões e issues abertos. Critério obrigatório pendente impede
   conclusão; mudar o escopo exige registrar a decisão e o backlog correspondente.

Identificar sempre **host**, **guest QEMU com rdk-kernel** ou **hardware físico**.
Mocks comprovam apenas o contrato simulado e não concluem integrações reais.
Aurora/MOUS nativos exigem execução na sessão do guest; prova no host permanece
classificada como protótipo. Ferramentas destinadas ao host são validadas nele.

Estados: **Pendente**, **Em desenvolvimento**, **Em validação**, **Concluído com
 evidências** ou **Bloqueado** (com dependência e issue). Uma regressão reabre a
validação afetada. Os rótulos históricos de conclusão de M001 a M005 preservam o
registro anterior, mas sua conformidade com esta regra está **em revisão de
evidências** até que cada critério tenha um registro completo. Não presumir
aprovação retroativa nem apagar resultados já comprovados.

Usar [o modelo de evidências](docs/evidence-template.md) para cada entrega.
A tabela abaixo resume o escopo; esta regra e os critérios detalhados são
obrigatórios cumulativamente para todos os marcos.

### Critérios Gerais (todos os marcos)
- [ ] Código original (não cópia de outros sistemas)
- [ ] Documentação em português claro, sem travessões
- [ ] Licença MIT preservada
- Versionar cada melhoria de código ou documentação em commits com escopo claro.
- Publicar no remoto as melhorias validadas e registrar a revisão testada.
- Corrigir regressões com novos commits que identifiquem a mudança anterior.
- Testes automatizados passando
- CI verde (quando aplicável)

### Critérios Específicos por Marco

| Marco | Critério Principal |
|-------|-------------------|
| M001 | Boot em QEMU RV64 com `RDK:BOOT:OK` |
| M002 | `rdkctl diagnose boot` funciona com log real |
| M003 | Alocação física e paginação Sv39 funcionando |
| M004 | Init em modo usuário, dois processos escalonam |
| M005 | IPC autorizado/recusado, serviço recupera de falha |
| M006 | Fundação do kernel validada conforme os portões da seção 7, com CI e evidências guest |
| M007 | AI Gateway com provedores mock |
| M008 | Provedores OpenAI e Anthropic reais |
| M009 | Política de IA, tool broker, capacidades |
| M010 | Sistema de plugins, MCP |
| M011 | Edição Server completa |
| M012 | Compositor gráfico, RDK Aurora |
| M013 | Desktop completo |
| M014 | RDK Assistant | 🔄 Em andamento | Overlay e sessão Rust do MOUS validados no host para consulta ao snapshot do kernel. Áudio nativo, permissões por serviço e fluxo completo de voz pendentes. Ver `MOUS.md`. |
| M015 | Release 1.0.0, auditoria de segurança |

---

## 6. Riscos e Mitigações

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Falha de virtualização aninhada no Proxmox | Média | Alto | Testar QEMU com TCG (sem KVM) |
| Falha de ferramentas cross-compilation | Baixa | Médio | Usar toolchains Debian estáveis |
| Falha de integração com provedores IA | Alta | Médio | Usar provedores mock primeiro |
| Falha de interface gráfica | Alta | Alto | Definir backend gráfico cedo |
| Falha de segurança (capacidades) | Alta | Alto | Revisão e testes de segurança em cada entrega; auditoria final no Marco 15 |
| Falha de desempenho | Média | Médio | Otimizar após funcionalidade completa |

---

## 7. Planejamento por evidências

A estimativa anterior de oito meses foi retirada: não havia decomposição nem
medição suficientes para sustentar datas. M005 está concluído no escopo de
boot RV64; M006 continua aberto. Estimar cada entrega após definir implementação,
dependências e testes. Progresso de protótipo host não conclui integração guest.

### Portões obrigatórios para um SO completo

1. **M006, fundação do kernel:** recuperar páginas por processo, tratar OOM,
   ampliar o loader ELF além dos executáveis de teste com link fixo, VirtIO Block com leitura/escrita,
   flush e persistência após reinício, IRQs e carga concorrente, homologação RV64.
   CI verde é necessária, mas cada cenário exige resultado observável no guest.
2. **Sistema utilizável sem GUI:** VFS, sistema de arquivos com recuperação após
   interrupção de escrita, processos carregados do disco, ABI versionada, runtime
   Rust/SDK, shell, arquivos, sockets userspace, DNS, relógio e fonte de entropia.
   Aceite: instalar, iniciar, salvar arquivo, reiniciar e recuperar seu conteúdo.
3. **M012/M013, Aurora nativo:** escolher e implementar o backend de renderização,
   compositor, entrada HID, foco, janelas, fontes, acessibilidade e protocolo de
   superfícies isoladas. Portar as dependências Qt ou fornecer backend nativo
   compatível. Aceite: duas aplicações independentes no guest rdk-kernel,
   teclado/mouse funcionais e falha de uma aplicação sem derrubar a sessão.
4. **Distribuição e segurança:** contas/permissões, segredos, TLS validado,
   pacotes/atualizações assinados, rollback, instalação, diagnóstico e recuperação.
   Revisar ameaças, parsers, DMA e fronteiras de privilégios em cada entrega;
   auditoria final complementa esses testes. IA/MOUS não bloqueiam boot ou login.
5. **Release utilizável:** matriz de hardware e limitações publicada, x86-64
   Intel/AMD homologados separadamente de RV64, testes prolongados de recursos,
   perda de energia, atualização interrompida e recuperação. Publicar resultados
   reproduzíveis; não declarar equivalência funcional ao Alpine sem cobertura.

Cada portão permanece aberto até ter commit, plataforma, comando de teste,
resultado e limitações registrados. M001 a M005 preservam seus escopos históricos;
não significam que memória virtual, drivers ou serviços estejam completos.

---

## 8. Referências

- Repositório: https://github.com/rsdenck/rdk-os
- Licença: MIT
- Arquitetura: Rust Microkernel / RISC-V 64-bit
- Emulador: QEMU virt
- Ambiente: Linux VM on Proxmox VE
- Visual Identity: RDK Aurora (DENCK #FF6A00, Aurora #A99BFF, Ciano #61D9E8)
- Criador: rsdenck | piptr@protonmail.com

---

## Release 1.0.0 Preparado

### Componentes Incluídos:
- **Microkernel Rust**: Boot verificado em QEMU RV64 (`RDK:BOOT:OK`)
- **IPC e Processos**: Mailbox IPC, validação de capabilities, 3 processos usuário (init/svc/cli)
- **Policy Engine**: 3 regras (ai.query, service.restart, default.deny)
- **AI Gateway**: Roteamento PQC-only, Ollama local, TLS dev opt-in
- **Qt Integration**: Host QML+Qt+Rust bridge (headless proof)
- **Guest Evidence**: QEMU RV64 nativo via UART (2 estados: PENDENTE → OK)
- **Framebuffer**: Groundwork documentado (`kernel/src/fb.rs`); bloqueado em QEMU 7.2.22

### Critérios de Aceite M001-M015:
- Boot em QEMU com `RDK:BOOT:OK`
- IPC autorizado/recusado com validação de capabilities
- Policy engine com 3 regras funcionando
- Gateway PQC-only operacional (túnel/Ollama/simulate/ dev-TLS)
- Interface host Qt+Rust validada headless
- Evidência nativa guest QEMU RV64 via UART
- Documentação completa em português

### Variáveis de Ambiente Principais:
- `RDK_AI_PQC_TUNNEL_URL` - Túnel PQC (obrigatório em produção)
- `RDK_AI_SIMULATE=1` - Modo debug/resposta simulada
- `RDK_AI_DEV_INSECURE_CLASSICAL_TLS=1` - TLS clássico opt-in (produção NÃO usa)

### Comandos de Verificação Rápida:
```bash
./build.sh                    # Build do kernel
./test-boot.sh 15            # Teste de boot QEMU
RDK_AI_SIMULATE=1 cargo run -p rdk-ai-gateway -- openai "test"  # Simulate mode
cargo run -p rdk-ai-gateway -- ollama "test"  # Ollama local
cargo run -p rdk-ai-gateway -- openai "test"  # PQC obrigatório (sem config)
```

*Documento gerado: Dezembro 2026 - Versão 0.5.0-dev*
*Documento gerado em: Dezembro 2026*  
*Versão do documento: 0.4.0-m4*

---

## 9. Issues Resolvidos (Backlog Zerado)

O backlog atual está em [ISSUES.md](ISSUES.md).

Todos os 9 issues do [relatório histórico](docs/issues-history.md) foram corrigidos, enviados ao repositório remoto e fechados:

| # | Issue | Correção | Commit | Status |
|---|-------|----------|--------|--------|
| 1 | [Build] `kernel/build.rs` hardcodes `riscv64-linux-gnu-as` | Suporta `RDK_AS`/`RISCV_AS` env vars, fallback mantido | `732c19b` | CLOSED |
| 2 | [Compile] `policy-test` não compila (API não exportada) | Imports corrigidos para `rdk_ai_core::policy::{*}`, broker endurecido | `535893c` | CLOSED |
| 3 | [Docs] gateway docs descrevem features não implementadas | `DEVELOPMENT_STATUS.md` corrigido para refletir comportamento CLI real | `67b0c97` | CLOSED |
| 4 | [Chore] `dead_code` extensivo em `policy.rs` | `#![allow(dead_code)]` com justificativa (API reservada) | `747e438` | CLOSED |
| 5 | [Build] perfis Cargo em manifests de pacotes | Removidos `[profile.*]` de `rdkctl/Cargo.toml` | `6b15e95` | CLOSED |
| 6 | [Kernel/Security] PMP permissivo e paging stubs | Sv39 real (walk/map/translate), `check_access_space`, PMP asm corrigido | `fde95ba` | CLOSED |
| 7 | [Chore] `POLICY_ENGINE_INIT` não usado | Remoção da variável morta | `6b15e95` | CLOSED |
| 8 | [Kernel] IPC `max_queue_size` ignorado / cópia | `get_endpoint_mut()` adicionado; `create_endpoint` valida tamanho | `15b81c4` | CLOSED |
| 9 | [API] tipos de policy não exportados | Re-exports de tipos/funções na raiz do crate | `076f03d` | CLOSED |

**Resultado:** backlog de issues zerado. Zero issues abertos no repositório remoto `rsdenck/rdk-os`.

**Validação final completa (2026-12-09):**
- Kernel boot QEMU: `RDK:BOOT:OK`, `RDK:INIT:modo usuario OK`, fluxo M5 `CLI:SEND→DENY→SVC:RECV→SVC:SEND→CLI:PONG` e init persistente (`RDK:INIT:SUPERVISOR:READY`), todos passando
- Host tests: `cargo test -p rdkctl` (26 passados), `cargo test -p rdk-ai-core` (4 passados), `cargo run -p policy-test` (todos M014/M015 passaram)
- Aurora Desktop (host): núcleo Rust 7/7 testes, bridge C++/Qt compilada, execução headless com Xvfb validada (casos Ok e Unavailable)
- Sem regressões observadas. Nenhuma funcionalidade removida.

### M006 com carga ampliada configurável

`python3 scripts/test-network.py --udp-duration 30 --tcp-bytes 65536` passou
em QEMU RV64: 2984 respostas UDP (2089716 bytes) em 30 segundos e quatro
sessões TCP com 262144 bytes agregados. RTT host p50 9,99 ms e p95 10,12 ms.
Os parâmetros são limitados e validados antes de iniciar QEMU. O teste UDP
é request/response, falha no primeiro timeout e não mede saturação ou perda
sob envio aberto. IRQs de dispositivo, armazenamento, loader e PVE seguem pendentes.

### M006 com validação de requisições de armazenamento

`kernel/src/block.rs` define requisições com campos privados e valida setor,
comprimento múltiplo de 512, limite de descritor u32 e capacidade do disco,
incluindo overflow aritmético. Cinco testes do kernel, build RV64 e boot QEMU
passaram. Esta é a base do issue #14; ainda não há transporte VirtIO Block,
fila DMA nem prova de persistência. A CI anterior (`2bad196`) passou no run
[48824648323](https://github.com/rsdenck/rdk-os/actions/runs/48824648323).

### M006: descoberta de disco no guest

Descoberta VirtIO Block moderno e capacidade validadas em QEMU RV64 com e
sem disco. [Registro reproduzível](docs/evidence/block-discovery.md).
Fila DMA, leitura/escrita/flush e persistência seguem pendentes no issue #14.

A regressão de descoberta de armazenamento agora integra a CI do pacote e
preserva UART, configuração e hash do kernel. Acrescentada prova de rejeição
do transporte legado. I/O de setores e persistência continuam pendentes.

### M006: I/O DMA, flush e persistência em QEMU

Transporte VirtIO Block síncrono implementado e validado no boot com disco
descartável: leitura/escrita, flush, 20 ciclos de fila, somente leitura, limites
e persistência entre guests. [Evidências](docs/evidence/block-io.md).
Ainda faltam API de serviço/userspace, IRQ, concorrência, recuperação por
timeout e persistência sob falhas físicas. Não conclui M006 nem o issue #14.

### M006: dispositivo sem FLUSH negociado

O driver inicializa VirtIO Block gravável quando FLUSH não é oferecido e
recusa a operação de FLUSH com `Unsupported`. QEMU RV64 7.2.22 com backend
`cache=unsafe`, `config-wce=off` e `write-cache=off` emite
`RDK:BLOCK:FLUSH:UNSUPPORTED:OK`; o fluxo com FLUSH suportado, somente leitura,
20 reutilizações e persistência após reinício também passou. Ver
[evidência](docs/evidence/block-no-flush.md). Esta validação não mede perda de
energia, IRQ, hardware físico nem carga prolongada. O issue #14 e M006 seguem
abertos.

### M006: serviço IPC de armazenamento experimental

Integração de leitura ao VirtIO Block por IPC_SEND/IPC_RECV com sessão privada,
PID e direitos verificados no kernel. Escrita sem direito é negada em U-mode.
Retorno de leitura limitado a 64 bytes por pedido. Ver docs/storage-ipc.md.
M006 permanece aberto: serviço síncrono sem IRQ, escrita/flush via serviço e
recuperação ainda pendentes.

### M006: leitura/escrita integral e flush por IPC

Oito fragmentos transferem setor de 512 bytes; montagem completa e vinculada
ao setor é exigida antes de commit. Flush autorizado e persistência no novo
guest validados, com comparação integral em U-mode e no host. Negação de
escrita, montagem incompleta, limites e formato inválido passaram.
[Evidências](docs/evidence/storage-ipc-rw.md). M006 segue aberto para IRQ,
concorrência, recuperação e demais critérios.

### M006: armazenamento assíncrono e recuperação limitada

IPC_SEND passa a enfileirar, IPC_RECV recebe conclusão; DMA begin/complete
sem espera em loop, progresso no timer. Até quatro sessões fixas com montagem
privada e seleção circular; um DMA ativo. PoC com dois processos, QueueFull,
40 leituras concorrentes, escrita/flush/persistência e timeout de leitura
injetado seguido de reset e retomada passou localmente. Não há repetição
automática de escrita incerta. Reset exige confirmação antes de reutilizar
DMA; limite de três recuperações por boot. Ver docs/storage-ipc.md.
Pendentes naquele ponto: IRQ, sessões dinâmicas, reset recusado/orçamento
esgotado e revogação em voo sob injeção de falhas. As provas posteriores de
IRQ estão registradas na seção abaixo. Não declarar recuperação completa.
A abertura interna agora retorna erro tipado e reverte endpoint se falhar ao
instalar o handle, mas mantém quatro slots fixos. A exaustão e o rollback agora
passam em QEMU, incluindo pool cheio e tabela de handles cheia. A abertura
dinâmica segue pendente. Ver [evidência de abertura](docs/evidence/m006-storage-open.md) e
[prova de capacidade no guest](docs/evidence/m006-storage-session-open.md).
- [x] Validar em guest a negativa de quinta sessão e o rollback do endpoint
  depois de esgotar a tabela de handles, sem panic e sem vazamento. A
  capacidade permanece em quatro sessões e a abertura dinâmica segue pendente.

### M006: matriz de recuperação com falhas injetadas

Suíte QEMU no serviço real valida revogação em fila/em voo, cancelamento em
fila, saída durante DMA, conclusão malformada, escrita e flush incertos sem
replay, descarte de montagem, orçamento esgotado, drenagem offline e reset
recusado sem nova submissão DMA. Logs com causa/operação/recuperações.
Encerramento do cliente passa a liberar sessão/endpoint após conclusão segura.
Regressão integrada à CI; política em docs/storage-ipc.md. Hardware/PVE, IRQ,
SMP, hotplug e administração de saúde/reset por IPC seguem pendentes.
A matriz em QEMU não autoriza declarar equivalência geral a sistemas maduros.

### M006: soak ampliado de armazenamento IPC

O perfil `RDK_STORAGE_SOAK_ROUNDS` aceita 1.024 ou 10.000 leituras por guest.
Uma execução local QEMU RV64 completou 10.000 leituras em cada um de dois
boots, verificou contrapressão, write/flush/read, conteúdo no host, leitura
após reinício e zero páginas vivas ao fim. A CI completa do commit `96d5f9d`
passou no [run `50121649434`](https://github.com/rsdenck/rdk-os/actions/runs/50121649434)
com o perfil de 1.024 leituras, que limita a duração da suíte. Soak de horas e
homologação PVE em VM dedicada seguem pendentes. Ver
[evidência do soak de 10.000 leituras](docs/evidence/m006-storage-ipc-soak-10000.md).

Na recuperação, o driver relê a capacidade com ConfigGeneration antes de
reinstanciar a fila. O pedido FLUSH é recusado localmente se a feature não foi
negociada. QEMU 7.2.22 passou na suíte de recuperação e no boot normal; ainda
falta um dispositivo de teste que omita FLUSH para provar a negação sem DMA.
Ver `docs/evidence/storage-recovery-refresh.md`.

### M006: interrupções PLIC de VirtIO em QEMU

O kernel descobre pelo FDT o PLIC e os endereços/IRQs de VirtIO no perfil
QEMU virt. O parser limitado aceita o contexto M-mode zero do hart 0, confere
phandle, número de células, fonte máxima e duplicatas. VirtIO
Block e Net removem a supressão de interrupções das filas, habilitam suas
fontes e reconhecem o status MMIO no trap. O handler não processa DMA nem
pilha de rede: sinaliza trabalho pendente. O idle M-mode executa storage e
rede fora do trap; o timer mantém o polling como fallback. A correção também
preserva `a0` e `t0` nos traps do kernel e mantém `mscratch` zerado ao restaurar
contexto M-mode.

QEMU 7.2.22 validou IRQ de Block em leitura, escrita/flush, reinício e matriz
de recuperação. A prova de storage observou a IRQ com MPP=M e concluiu IPC
após retorno do idle. VirtIO Net passou DHCP, UDP, quatro emissores concorrentes
sem perda, quatro sessões TCP e IPv6 link-local com marcador de IRQ exigido.
As evidências reproduzíveis e UARTs estão em
[`docs/evidence/m006-virtio-irq.md`](docs/evidence/m006-virtio-irq.md).
O teste guest encontrou oito nós VirtIO, passou com IRQ de Block e Net e tem
testes unitários de FDT válido, truncado e com limites inconsistentes em
[`docs/evidence/m006-fdt-irq.md`](docs/evidence/m006-fdt-irq.md).

A CI `49521554101` expirou durante recuperação; `49526068522` retornou status
de payload malformado após revogação. A causa no contrato era a ordem de
validação: `poll()` interpretava o payload antes de revalidar a capability da
sessão. Agora a capability é conferida primeiro e payloads de sessões
revogadas recebem negação sem passar pelo parser. O selftest inclui um
cabeçalho deliberadamente malformado após revogação e confirma ausência de
DMA. Oito execuções locais passaram. A CI `49535032938` passou mais oito
execuções em QEMU 8.2.2, incluindo revogação com payload malformado e negação
sem DMA. Logs e hash estão em
`docs/evidence/m006-virtio-irq/recovery-rootfix-ci-49535032938/`.

Limites ainda abertos: parser e contexto limitados ao perfil QEMU virt;
somente Block e Net usam o caminho. Não há prova de tempestade, IRQ espúria
injetada, hotplug, coalescência, quotas, SMP, outros controladores ou hardware físico/PVE. O timer
continua como fallback, e a rede ainda não bloqueia processos esperando por
eventos. M006 e issues #13/#14 continuam em andamento.

### Homologação PVE: arquitetura verificada

Preflight executado no host Proxmox real: gerenciador oferece x86_64/aarch64,
imagem atual RV64. `scripts/pve-preflight.py` preserva versão, arquitetura e
hash sem mutações. [Evidência](docs/evidence/pve-preflight.md). Validar RV64
em VM dedicada com emulação interna não equivale a validar um port x86-64
em VM nativa. Issue #15 permanece aberto; nenhum boot PVE foi comprovado.

### Requisito de instalação multiplataforma

Alvos obrigatórios: x86-64 (Intel e AMD, homologados separadamente), AArch64
e RV64 preservado. Intel/AMD são fornecedores do mesmo alvo x86-64; CPUs,
firmware e periféricos têm matriz de homologação própria. Para cada alvo,
exigir boot, traps, memória protegida, processos, IPC, scheduler, drivers,
persistência, instalação em disco, atualização/rollback e Aurora nativo.
Compilação ou mensagem serial isolada não conclui instalação nem port.

AArch64 ganhou entrada inicial em assembly e PoC QEMU virt: stack, BSS
e UART PL011. Ainda falta conectar essa entrada ao núcleo Rust independente
de arquitetura e aos serviços. x86-64 permanece pendente de boot próprio,
UEFI, long mode, paginação/APIC e ring 3. Nenhum desses alvos está instalável
no estado atual. Evidências: docs/evidence/aarch64-early-boot.md.

### M012/M013: referência gráfica oficial e dois temas

A especificação canônica passa a ser graf/SISTEMA_GRAFICO.md e a implementação
fornecida em graf/Aurora, com galeria e animações originais preservadas.
Aurora Original mantém a paleta original; Aurora Laranja altera luzes/ondas
sem mudar composição, dock, ícone, métricas ou interação. Seleção em Preferências.
Testes QML validam ambos os temas no host; Rust do pacote tem teste separado.
Pendente: integrar os contratos tipados já existentes, substituir dependências
Linux (/proc, parecord, espeak, Vosk/Python) por serviços RDK e portar runtime
Qt/renderização/entrada para o guest. Empacotamento atual do protótipo anterior
não constitui entrega desse novo visual. M012/M013 permanecem abertos.

### Catálogo completo de aplicações e SDK

[APPLICATIONS.md](APPLICATIONS.md) incorpora 71 aplicações/componentes, dois
componentes web adicionais e 14 bibliotecas. Todos são escopo de produto com
entrega nativa pendente, salvo evidências específicas publicadas posteriormente.
Protótipos host não autorizam marcar aplicações como instaláveis.

| Frente | Dependência de engenharia | Evidência de conclusão |
|---|---|---|
| APIs e serviços comuns | M006, memória, loader, IPC, VFS e identidades. | Processo nativo usa apenas handles concedidos; revogação e recuperação verificadas. |
| Essenciais Aurora | M012/M013, compositor, entrada, persistência e sessão. | Uso real, acessibilidade, salvamento e reabertura no guest. |
| RDK Office | Arquivos, formatos, cálculo, gráficos e exportação. | Fluxo MOUS de gastos, gráfico e PDF com conteúdo e persistência conferidos. |
| Browser, Engine e Search | Rede userspace, DNS, TLS e isolamento web. | Pesquisa sem janela, fontes conservadas e página renderizada em processo restrito. |
| Comunicação | Rede, credenciais e protocolos. | Destino de teste confirma efeito; recuperação evita duplicação. |
| Multimídia | Áudio/vídeo, codecs e permissões. | Captura/reprodução/edição real, sem expor dispositivo a processo não autorizado. |
| Desenvolvimento e infraestrutura | SDK, ferramentas, protocolos e suporte de virtualização/isolamento. | Operações verificadas em recursos de teste; não presumir ABI Linux ou OCI funcionais. |
| Segurança e IA | Entropia, cofre, auditoria, privacidade, quotas e compute. | Acesso permitido/negado, consentimento e recuperação demonstrados. |
| Loja e atualização | Instalação, pacotes assinados e rollback. | Instalar, atualizar, remover e restaurar aplicação no guest. |

Cada aplicação deve ganhar contrato versionado, testes e registro por commit
em docs/evidence/, conforme a seção 5. Não atribuir prazo ou percentual sem
decomposição técnica. Ordem: fundação/SDK, essenciais, Office e fluxo MOUS,
internet, comunicação, mídia e expansão de desenvolvimento/IA. Dependências
de segurança acompanham todas as frentes. Não criar um processo por biblioteca
sem necessidade de isolamento. Temas oficiais: Obsidiana e Alvorada, acento laranja.

### RDK Search: pesquisa nativa coordenada pelo MOUS

Adotado [RDK_SEARCH.md](RDK_SEARCH.md): rdk-search passa a motor central;
rdk-web-search é a fachada web, e Nexus seu cliente de busca universal.
Componentes adicionais: crawler, index, rank, semantic, dns e research.
Resolvedores indicados: Cloudflare, Google, Quad9, OpenDNS e AdGuard, com
preferência/fallback configuráveis; DNS não fornece resultados de conteúdo.

Ordem: sockets/DNS/TLS nativos, contratos de jobs, pesquisa federada, coleta
isolada e índice, ranking/semântica, síntese MOUS e integração Aurora.
Aceite: fontes independentes reais, referências preservadas, desambiguação,
cache/fallback/timeout, quotas/cancelamento, destino privado recusado sem
capability, revogação e resultado parcial em falha. Autonomia cobre recursos
disponíveis e autorizados. Não afirmar exaustividade nem pesquisa concluída
com respostas simuladas, nomes de provedores ou apenas documentação.

### RDKFS: sistema de arquivos próprio em Rust

[RDKFS.md](RDKFS.md) define a fronteira: rdk-fs cliente, VFS, rdkfs-service
isolado e biblioteca no_std rdkfs. Codec de superbloco v0 iniciado, com CRC,
limites, rejeição de versão/features e testes de corrupção. O formato é
experimental; não existe mkfs, mount ou arquivo RDKFS persistente ainda.

Próximas entregas: adaptador IPC de blocos, alocação/metadados, transações
e raízes redundantes, ferramentas, VFS/serviço e root filesystem instalável.
Exigir falha entre setores/flush, disco cheio, corrupção, serviço reiniciado
e autorização/revogação. IA usa eventos e índices derivados autorizados,
fora do caminho crítico de commit. Não bloquear operações de arquivos em IA.
M006 segue com sua fundação de memória/loader/I/O; RDKFS/VFS são necessários
ao sistema utilizável sem GUI e à instalação, sem reabrir marcos já fechados
por mera ampliação documental de escopo.

### MOUS como plano de controle nativo do sistema

A direção em MOUS_CONTROL_PLANE.md substitui a descrição da IA apenas como
cliente do RDKFS. Usuário escolhe provedor/modelo e autentica por token ou
fluxo oficial suportado. Provedor recebe manifesto técnico e ferramentas
do RDK; MOUS mantém a sessão de gestão e executor local aplica as ações.
Contrato inicial de contexto em rdk-ai-core::control_plane, com origem,
inventário, autoridade e limite de tamanho. Pendente: inventário observado,
cofre e autenticação real por adaptador, migração dos prompts legados, tools
tipadas, execução e recuperação nativas. Testar troca/revogação de provedor,
contexto desatualizado e ausência de duplicação em resultados incertos.

### RDK PROTO: protocolo nativo entre servidores RDK OS

Adotado o requisito em RDK_PROTO.md, usando rsdenck/rdk-proto como referência.
Revisão examinada: 3b78d7591f6086cddac4b7ac25c5545e19dc1ae6 (Go, módulo
rsproto, nomes internos RS). A integração é um serviço userspace sobre a
rede nativa, separado do IPC local e das APIs dos provedores de IA.

Ordem: corrigir baseline global da referência, fixar perfil/versionamento,
validar segurança/identidade, portar codecs/estado para Rust com vetores
diferenciais, integrar rede/persistência e provar dois guests. Testar
reentrega, idempotência de efeito, revogação, reconexão e estado perdido.
Criptografia própria sem auditoria não comprova segurança ou PQC. Rootfs,
replicação/consenso e administração remota exigem protocolos adicionais.
O baseline global falhou por rsproto/rsstore ausente em dois programas de
teste; registrar evidência e correção antes de declarar a referência aprovada.
