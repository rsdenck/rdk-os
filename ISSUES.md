# RDK OS · Falhas conhecidas e backlog do kernel

Este índice acompanha os critérios de maturidade do kernel antes da
homologação no PVE e da retomada do Desktop. O [relatório histórico
de bugs](docs/issues-history.md) guarda a análise anterior e seus
identificadores originais.

| Prioridade | Issue | Lacuna conhecida | Evidência para conclusão |
|---|---|---|---|
| Em andamento | [#10](https://github.com/rsdenck/rdk-os/issues/10) · Ciclo de vida e recursos | OOM guest prova dois serviços falhados simultaneamente, adiamento dos restarts por exaustão e fragmentação. Soak de 500 ciclos passou em 88,79 s, com recuperação independente e reclaim total em cada ciclo; QEMU usou 99,63% de um núcleo no host. | Falta executar soak prolongado com serviços de produto fazendo trabalho concorrente e medir retenção do heap durante operação. O teste atual é uma sequência de recuperação no kernel, não carga concorrente de serviços de produto. Ver [evidência de 500 ciclos](docs/evidence/m006-memory-fragmentation/soak500/). |
| Corrigido em QEMU | [#25](https://github.com/rsdenck/rdk-os/issues/25) · CPU em repouso | A tarefa de preempção mantinha um núcleo ocupado. | [Amostras de 5 s](docs/evidence/cpu-memory.md) mostram 100,2% antes e 0,8% depois. A CI verifica timer e rede em perfis separados. |
| Resolvido | [#11](https://github.com/rsdenck/rdk-os/issues/11) · Capabilities IPC | ABI U-mode de delegação/revogação implementada com direitos estritamente atenuados, sem delegação transitiva; revogação remove cópias diretas e saída do concedente recolhe concessões. | QEMU prova deny sem direito, deny de escalada, transferência, uso real, revogação e negação do handle revogado; PID/handle inválidos também são recusados. `docs/capabilities.md`. |
| Resolvido | [#12](https://github.com/rsdenck/rdk-os/issues/12) · Supervisor init | Backoff monotônico exponencial e duas entradas de serviço supervisionadas pelo mesmo init. Orçamentos de restart independentes; exaustão não causa loop de restart e init permanece ativo. | QEMU prova três restarts (tentativas 1 e 2), dois eventos de exaustão, ping/pong, capability e init persistente; unidade Rust valida atrasos 1x/2x/4x e teto 64x. |
| Backlog | [#26](https://github.com/rsdenck/rdk-os/issues/26) · Formatação Rust e CI | `cargo fmt --all -- --check` encontra divergências de formatação em vários módulos Rust. A verificação global ainda não é gate da CI. | Normalizar em commits revisáveis, adicionar o verificador à CI e manter a suíte funcional verde. |
| Em andamento | [#13](https://github.com/rsdenck/rdk-os/issues/13) · Preempção e interrupções | RX VirtIO usa 128 descritores. A fila UDP de respostas pendentes comporta 1.024 datagramas. Polling CLINT adaptativo a 500 microssegundos, com orçamento de 2.048 ticks e resfriamento de 20 intervalos normais, passou 1.024/1.024 sob spin stress e p95 de 267,65 ms. Soak UDP de 300 s passou com 870.993 respostas, 610.128.729 bytes e zero perdas na rajada de oito clientes. A primeira IRQ pendente antecipa o compare do CLINT; duas amostras mediram 23.986 e 37.797 ticks, cerca de 2,40 ms e 3,78 ms, até o poll adiado. CI completa dos commits `9b0ee16` e `43e22ef` passou nos runs `50071402632` e `50052860682`. | Completar API wait/wake para clientes U-mode, medir CPU guest sob carga, repetir distribuição de latência e testar tempestade/espúria, hotplug, SMP e outros controladores. Carga de aplicação não injeta IRQ espúria ou linha travada. A CPU medida no soak é do processo QEMU no host, não do guest. Tentativas de egress repetido e de controle por progresso causaram panic e foram removidas. Ver [evidência de polling após IRQ](docs/evidence/m006-net-irq-event-poll.md), [evidência do soak de 300 s](docs/evidence/m006-network-soak-300s.md), [evidência do soak e CPU](docs/evidence/network-soak-cpu.md), [evidência de polling](docs/evidence/m006-network-poll-budget.md), [descoberta FDT](docs/evidence/m006-fdt-irq.md), `docs/evidence/network-pending-queue/` e `docs/evidence/network-saturation.md`. |
| Alta | [#14](https://github.com/rsdenck/rdk-os/issues/14) · Armazenamento | A CI `49526068522` revelou que uma sessão revogada podia receber status de payload malformado, pois `poll()` interpretava o cabeçalho antes de revalidar a capability. A validação da capability da sessão agora precede o parser. O teste cobre payload deliberadamente malformado após revogação e exige negação sem DMA. Oito execuções locais e oito execuções na CI `49535032938` passaram. `open()` retorna erros tipados, e QEMU prova que o pool cheio é negado sem panic e que a falha ao instalar handle reverte o endpoint. Soak local executou 10.000 leituras IPC por guest em dois boots, com contrapressão por operação, write/flush/read e páginas livres; o perfil CI de 1.024 leituras passou no run [`50121649434`](https://github.com/rsdenck/rdk-os/actions/runs/50121649434). | Carga de horas, recuperação por falha física de flush, outros controladores FDT, hotplug, tempestades, IRQ espúria injetada, SMP, abertura dinâmica e homologação PVE em VM dedicada seguem pendentes. Ver [soak de 10.000 leituras](docs/evidence/m006-storage-ipc-soak-10000.md), além de `docs/evidence/m006-storage-open.md`, `docs/evidence/m006-storage-session-open.md`, `docs/evidence/m006-virtio-irq.md`, `docs/evidence/m006-fdt-irq.md`, `docs/evidence/m006-virtio-irq/recovery-rootfix-local/`, `docs/evidence/m006-virtio-irq/recovery-rootfix-ci-49535032938/` e referências existentes de armazenamento. |
| Resolvido | [#16](https://github.com/rsdenck/rdk-os/issues/16) · Capacidade de fila IPC | Capacidade por endpoint aplicada ao envio e à movimentação do ring buffer. | Selftest QEMU valida capacidade 1, capacidade máxima 4, contrapressão, FIFO e wrap-around (`RDK:M5:IPC:QUEUE:OK`). |
| Homologação | [#15](https://github.com/rsdenck/rdk-os/issues/15) · PVE | O cenário dedicado de homologação ainda precisa passar pelo ciclo completo. | Artefato identificado, UART e resultados de boot, operação, reinício e parada anexados ao issue. |
| Resolvido | [#21](https://github.com/rsdenck/rdk-os/issues/21) · Timeout CI Aurora | O job Aurora atingiu o limite de 15 minutos durante a instalação Qt e a prova headless. O limite foi ampliado para 30 minutos. | Execução [48581575529](https://github.com/rsdenck/rdk-os/actions/runs/48581575529) passou com validação completa. |

## MOUS no Aurora

| Issue | Dependência pendente |
|---|---|
| [#17](https://github.com/rsdenck/rdk-os/issues/17) | Áudio nativo, reconhecimento local e níveis efetivos de captura e reprodução. |
| [#18](https://github.com/rsdenck/rdk-os/issues/18) | Serviço e overlay funcionando na sessão Aurora dentro do guest RV64. |
| [#19](https://github.com/rsdenck/rdk-os/issues/19) | Serviços autorizados, pesquisa, rascunho e envio verificado usando caixa de teste. |
| [#20](https://github.com/rsdenck/rdk-os/issues/20) | Telemetria real de CPU e memória do convidado para painel e voz. |

## Proteção ELF no M006 ([#24](https://github.com/rsdenck/rdk-os/issues/24))

[Prova de 56a791d](docs/evidence/elf-permissions.md) em QEMU RV64. O firmware
isolado trava os segmentos do kernel em M-mode. O boot normal protege os
processos ELF via PMP. Permanece pendente manter W^X na imagem do próprio
kernel durante o boot normal sem expor seus segmentos a U-mode. O critério
é repetir as quatro negações em M-mode com init ativo, confirmar a negação
de leitura do kernel em U-mode e manter o fluxo IPC após trocas de contexto.
A análise confirmou que o PMP base não fornece regras distintas para M-mode
e U-mode na região do kernel. Smepmp/MML é a dependência padronizada. QEMU
7.2.22 não aceita `smepmp=true` no modelo `rv64` usado pelo projeto, e o
modelo `max` não existe nessa versão. Não escrever MML sem suporte e plano
de configuração verificados. Ver [viabilidade e critério de fechamento](docs/evidence/m006-smepmp-feasibility.md).

## CPU e memória do M006

## Carga sustentada de rede no M006

Uma regressão inicial recebeu 1 de 8 datagramas UDP concorrentes em QEMU RV64.
A fila de aplicação com 64 pacotes removeu as perdas na carga controlada de
quatro emissores: 128 de 128 respostas, inclusive sob spin-stress. Medições
equivalentes sem spin-stress mostram RTT p95 crescente de 249 ms, 551 ms e
1167 ms para 1, 2 e 4 emissores. Faltam soak, saturação, redução de latência e
IRQ VirtIO. Ver [carga sem perdas](docs/evidence/network-queue64.md) e
[latência](docs/evidence/network-latency.md).

O guest RV64 processou 2.973 datagramas UDP em 30 segundos e quatro sessões
TCP paralelas de 32 KiB, com conteúdo validado. Uma prova posterior executou
60 segundos de UDP, 1.024 datagramas concorrentes sem perda e quatro sessões
TCP de 32 KiB. O harness também amostrou a CPU do processo QEMU no host. Os
resultados não medem CPU do guest, perda sob envio aberto ou throughput máximo.
IRQ VirtIO e polling já têm prova no perfil QEMU; wait/wake por evento,
tempestade, SMP e outros controladores permanecem no issue #13. Ver
[evidência do soak e CPU](docs/evidence/network-soak-cpu.md).

A tarefa introduzida em `c6a34e2` permanecia pronta após provar a preempção.
A correção `0e2c98d` limita a carga permanente ao build de estresse.
No alocador inicial de `f3900b9` a liberação era vazia e as tabelas
Sv39 de `fde95ba` ignoravam os índices superiores ao criar mapeamentos.
Essa estrutura estava inativa no boot normal. A revisão `7a4dd4b` valida
os índices e recupera memória de processos e tabelas. A medição do QEMU
no host não resolve a telemetria nativa do [#20](https://github.com/rsdenck/rdk-os/issues/20).

## Evidência local

A revisão de desenvolvimento `e049621` passou no build e nas provas
QEMU RV64 de boot, IPC, isolamento PMP, TCP/UDP, DHCPv4, IPv6 link-local
e descoberta xHCI. As falhas provocadas de leitura entre processos,
escrita em código e execução na stack fazem parte do teste de contenção.
O teste passa quando o kernel encerra os processos de prova e os demais
concluem o ping/pong. A homologação no PVE segue o issue [#15](https://github.com/rsdenck/rdk-os/issues/15).

A prova `RDK:M5:LIFECYCLE:OK` executa 65 ciclos no kernel, reutiliza
slots de processos e endpoints, confere a limpeza da stack e verifica
a drenagem de mensagens após a saída do dono. O teste de boot também
confirma em U-mode que o cliente recebe o pong após a saída do serviço.

## Validação M005 (2026-12-10)

Os critérios dos issues #11 e #12 passaram localmente com `./build.sh`,
`./test-boot.sh 20`, `cargo test --locked -p rdk-kernel`,
`cargo test --locked --workspace --exclude rdk-kernel` e
`python3 scripts/test-network.py`. A suíte QEMU comprova dois serviços,
três restarts no total, backoff, duas exaustões, grant/use/revoke/deny e
continuidade do init. M006 já tem preempção CLINT, espera/wake de IPC e polling
VirtIO por timer em QEMU. A regressão também valida carga UDP sustentada e TCP
simultâneo; seguem pendentes armazenamento sob carga, interrupções reais de
dispositivo, homologação no PVE e permissões ELF aplicadas por um loader.

## Progresso M006: preempção CLINT

QEMU RV64 validou o comparador CLINT `mtime/mtimecmp` em M-mode. Uma tarefa
userspace intencionalmente infinita (sem syscall de yield) foi interrompida,
marcou `RDK:M006:TIMER:PREEMPT:OK` e permitiu que init, serviços e o ping/pong
IPC completassem. Na entrega inicial, `./build.sh`, `./test-boot.sh 20`, os
testes Rust e `scripts/test-network.py` passaram. A prova de rede cobre DHCPv4,
TCP/UDP IPv4, NDP/UDP IPv6 link-local e PCIe/xHCI; ainda falta validar a mesma
prova sob tráfego sustentado concorrente com a tarefa preemptiva.

IPC agora marca processos `Blocked` no `recv` vazio e acorda um receptor após
envio; saída do dono acorda todos os receptores para observar `EndpointClosed`.
O teste unitário cobre seleção por endpoint e múltiplos waiters. O primeiro
teste de rede após essa mudança encontrou timeout UDP: com todos os serviços
bloqueados, polling apenas em traps de usuário não recebia pacotes. O polling
VirtIO limitado foi conectado ao timer. Depois da correção, `./build.sh`,
`./test-boot.sh 20`, testes Rust do kernel/workspace e `scripts/test-network.py`
passaram; a regressão exige `RDK:M006:NET:TIMER_POLL:OK` e valida DHCPv4,
TCP/UDP IPv4, NDP/UDP IPv6 e xHCI com a tarefa U-mode sem yield presente.
Uma regressão adicional manteve UDP por 3 s com payloads variados de até 1400
bytes e validou quatro sessões TCP simultâneas (8 KiB por sessão), enquanto a
tarefa U-mode sem yield permanecia ativa. Duas execuções passaram: 298 respostas
UDP / 208159 bytes em cada execução e 32768 bytes TCP simultâneos. O teste
imprime p50/p95 de RTT medido host→guest→host (aprox. 10 ms neste QEMU); essa
métrica inclui host, QEMU e a rede de teste, não representa latência isolada do
kernel. Armazenamento sob carga e interrupções próprias do dispositivo ainda
estão pendentes.

Na CI `48645893083`, o teste de rede conferiu a UART antes do ping/pong final;
`48647081410` mostrou que o limite de 10 s do boot também podia terminar
antes da sequência completa de supervisão. Em `48689646077`, a preempção
expôs outras premissas inválidas: a UART não garante ordenação de marcadores
emitidos por processos diferentes e os eventos de backoff pertencem a serviços
concorrentes. O teste de rede agora espera o marcador final; cada boot reserva
20 s; e o teste valida contagens agregadas e ordem causal por fluxo, sem ordenar
eventos independentes. As correções passaram localmente e a CI completa ficou
verde no run [48693393817](https://github.com/rsdenck/rdk-os/actions/runs/48693393817)
para o commit `d7eaf64`.

Na entrega seguinte, o commit `47b67b7` adicionou wait/wake de IPC e polling
VirtIO por timer. Os critérios parciais e evidências do issue #13 foram
atualizados; o CI completo passou em [48767339683](https://github.com/rsdenck/rdk-os/actions/runs/48767339683).

### M006: carga ampliada configurável

`python3 scripts/test-network.py --udp-duration 30 --tcp-bytes 65536` passou
em QEMU RV64: 2984 respostas UDP (2089716 bytes) em 30 segundos e quatro
sessões TCP com 262144 bytes agregados. RTT host p50 9,99 ms e p95 10,12 ms.
Os parâmetros são limitados e validados antes de iniciar QEMU. O teste UDP
é request/response, falha no primeiro timeout e não mede saturação ou perda
sob envio aberto. IRQs de dispositivo, armazenamento, loader e PVE seguem pendentes.

### M006: validação de requisições de armazenamento

`kernel/src/block.rs` define requisições com campos privados e valida setor,
comprimento múltiplo de 512, limite de descritor u32 e capacidade do disco,
incluindo overflow aritmético. Cinco testes do kernel, build RV64 e boot QEMU
passaram. Esta é a base do issue #14; ainda não há transporte VirtIO Block,
fila DMA nem prova de persistência. A CI anterior (`2bad196`) passou no run
[48824648323](https://github.com/rsdenck/rdk-os/actions/runs/48824648323).

### Revisão de maturidade e reserva física

O roadmap tinha prazo de oito meses sem base verificável e critérios de M006
resumidos a CI/documentação. A seção 7 agora exige portões de kernel, sistema
userspace, Aurora guest, distribuição segura e homologação.

O antigo alocador físico publicava o incremento antes de verificar a capacidade.
A correção histórica verificava o limite antes de avançar o cursor. Em
`7a4dd4b` um bitmap substituiu o cursor. A validação permanece em um hart.

### Backlog transversal: auditoria de evidências

Revisar M001 até M005 e todas as entregas parciais conforme a seção 5 do roadmap.
Para cada critério, recuperar ou produzir registro reproduzível com PoC
funcional, commit, ambiente e artefatos preservados. Os resultados históricos
permanecem registrados; a conformidade documental está em revisão. Aplicar
a mesma exigência a M006 e a todos os marcos posteriores.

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

### Contrato de armazenamento por endpoints

Implementado processamento de pedido/resposta de 16 bytes com operações
read/write/flush, campos reservados e autorização por direito. PoC interna
do boot percorre endpoints reais e verifica autorização/negação. Nove testes
unitários passaram e UART emitiu RDK:STORAGE:IPC:CONTRACT:OK.
Não é ainda serviço acessível a U-mode: identidade/capability devem ser
resolvidas pelo kernel antes da execução; operação ainda não chama o driver.
Esta entrega parcial não conclui serviço nem M006.

### Serviço IPC de leitura conectado ao VirtIO Block

Sessão privada ligada à syscall IPC_SEND; identidade e direitos resolvidos
no kernel. Cliente U-mode envia escrita (negada por Read-only) e leitura
(real no disco moderno, erro explícito sem disco). Resposta por IPC_RECV.
Contrato: docs/storage-ipc.md. Exposição de escrita/flush, sessões dinâmicas,
limites por volume, IRQ e recuperação seguem pendentes.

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
O perfil combinado mantém a matriz determinística em polling e depois habilita
IRQ para operação IPC runtime. Oito boots validaram IRQ real com DMA ativo,
poll adiado e cliente concorrente após a matriz. As falhas injetadas ainda não
rodam pelo caminho IRQ. Pendentes: sessões dinâmicas, concorrência SMP, storm,
hotplug e hardware/PVE. Ver `docs/evidence/m006-storage-recovery-irq.md`.
Não declarar recuperação completa.

### M006: matriz de recuperação com falhas injetadas

Suíte QEMU no serviço real valida revogação em fila/em voo, cancelamento em
fila, saída durante DMA, conclusão malformada, escrita e flush incertos sem
replay, descarte de montagem, orçamento esgotado, drenagem offline e reset
recusado sem nova submissão DMA. Logs com causa/operação/recuperações.
Encerramento do cliente passa a liberar sessão/endpoint após conclusão segura.
O perfil IRQ combinado validou oito boots após a matriz de falhas, mantendo o
polling durante injeções e exigindo IRQ real com operação ativa no cliente
runtime. Regressão integrada à CI; política em docs/storage-ipc.md. Hardware/PVE,
storm, SMP, hotplug, sessões dinâmicas e administração de saúde/reset por IPC
seguem pendentes.
A matriz em QEMU não autoriza declarar equivalência geral a sistemas maduros.

CI da matriz de recuperação aprovada para `d264de1`: [49148888958](https://github.com/rsdenck/rdk-os/actions/runs/49148888958), incluindo Rust, boot/rede/armazenamento e Aurora host.

### M006: soak ampliado de armazenamento IPC

O perfil `RDK_STORAGE_SOAK_ROUNDS` permite 1.024 ou 10.000 leituras por guest.
QEMU RV64 completou 10.000 leituras em cada um de dois boots, com QueueFull
por operação, verificação de conteúdo no host, persistência após reinício e
`LIVE_PAGES=0` ao encerrar. Evidência em
`docs/evidence/m006-storage-ipc-soak-10000.md`. A CI mantém 1.024 leituras por
guest para limitar duração. Soak de horas, falha física, SMP, hotplug e PVE
seguem pendentes no issue #14.

### #15: preflight real Proxmox

Arquiteturas gerenciadas x86_64/aarch64; kernel atual RV64. Evidência em
docs/evidence/pve-preflight.md. Escolher VM dedicada com emulação RV64 interna
ou concluir port x86-64 para boot nativo. Não declarar homologação por mera
consulta de infraestrutura. Preflight automatizado não modifica VMs.

### Portabilidade AArch64/x86-64

Primeira PoC AArch64 passa em QEMU com entrada/stack/BSS/PL011. Não representa
port do kernel Rust nem instalação. Faltam traps, paginação, processos e todos
os serviços nesse alvo. x86-64 Intel/AMD exige boot e homologação separados.
Consultar docs/evidence/aarch64-early-boot.md e matriz no roadmap.

### Falha CI AArch64: ROM de rede padrão

Run 49151879726, job aarch64-early-boot: QEMU 8.2.2 encerrou com
`failed to find romfile "efi-virtio.rom"` antes da entrada no kernel.
O teste habilitava a interface padrão implicitamente, apesar de não usar rede.
Corrigido com `-nic none`; saída prematura agora informa status e stderr.
Release passa a exigir também a aprovação do job AArch64. UART original
preservada em docs/evidence/aarch64-ci-failure/.

Falha AArch64 resolvida no commit `0ba7a97`, issue [#22](https://github.com/rsdenck/rdk-os/issues/22). CI completa [49152147736](https://github.com/rsdenck/rdk-os/actions/runs/49152147736) verde; evidência em docs/evidence/aarch64-ci-fixed.md.

### Falha no verificador de ordem do boot

O run [49374401967](https://github.com/rsdenck/rdk-os/actions/runs/49374401967)
passou Rust e AArch64, mas o test-boot rejeitou uma ordem legítima. O processo
U-mode de teste PMP pode executar antes do primeiro marcador de init devido ao
escalonamento round-robin. O verificador exigia o inverso. Ajustado para exigir
que o teste PMP venha após `RDK:BOOT:OK`, mantendo a ordem dos faults e do
supervisor. Log preservado em `docs/evidence/ci-pmp-order/`. A correção passou
em [49377917568](https://github.com/rsdenck/rdk-os/actions/runs/49377917568).

### Aurora gráfico oficial

Pacote graf/Aurora adotado como referência. Implementados temas Original e
Laranja no host, com teste QML e capturas. O host carecia de Qt.labs.folderlistmodel;
dependência instalada localmente e acrescentada à CI. Faltam integração da
ponte de serviços e empacotamento do novo visual; dependências Linux do pacote
impedem tratar essa execução como desktop nativo do rdk-kernel.

### Backlog de aplicações nativas

Catálogo em APPLICATIONS.md: fundação de SDK/serviços antes dos aplicativos.
Separar rdk-audio editor de service/audio; exportação Office de rdk-pdf leitor;
rdk-search de rdk-web-search; memória contextual /mem/ de memória física.
Office/MOUS exige planilha, gráfico e PDF reais; navegador exige engine isolado
e serviço de pesquisa independente. Containers/VMs dependem de suporte RDK
validado, sem presumir Linux. Todas as aplicações seguem os critérios de
evidência do roadmap; painéis host e respostas simuladas não concluem itens.

### Backlog RDK Search

Contratos e matriz de aceite em RDK_SEARCH.md. Ainda faltam sockets userspace,
DNS/TLS nativos, adaptadores de conteúdo, crawler isolado, índices, ranking,
semântica e síntese MOUS integrada ao guest. Provar tratamento de timeouts,
fallback, URLs/redirects privados, nomes ambíguos e revogação. Provedores DNS
não são fontes de pesquisa. Não marcar o pipeline como entregue por catálogo.

### RDKFS experimental

Biblioteca no_std rdkfs iniciada: superbloco v0, CRC e validação estrita.
Backlog em RDKFS.md: adaptador de volume, alocação, metadados, transações,
raízes redundantes, mkfs/verificador, mount/VFS e root filesystem. Codec não
comprova persistência de arquivos. Exigir crash consistency, limites, disco
cheio e isolamento antes de uso em dados reais.

### Integração do plano de controle MOUS

Contrato de manifesto/prompt inicial em rdk-ai-core::control_plane. Falta
coletor de contexto real, cofre e autenticação dos provedores, migração dos
geradores de prompt duplicados/legados e executor de gestão nativo. Não
tratar snapshot fixo M015 como estado observado nem login de conta genérico
como integração de API validada. Critérios em MOUS_CONTROL_PLANE.md.

### RDK PROTO: baseline e integração nativa

Referência rsdenck/rdk-proto, revisão 3b78d759. Go 1.24.0: go test ./...
falha em rsstore_compact_test e rsstore_testdebug por import rsproto/rsstore
ausente; pacotes principais reportaram sucesso. A referência declara
criptografia própria sem auditoria e o link isolado não autentica identidade.
Corrigir baseline, definir perfil/identidade e interoperabilidade Go/Rust
antes da PoC de dois guests. Evidência em docs/evidence/rdk-proto-reference.md;
plano em RDK_PROTO.md. Não há port Rust ou segurança de produção comprovados.

Rastreio da integração RDK PROTO e do baseline falho: [issue #23](https://github.com/rsdenck/rdk-os/issues/23).
