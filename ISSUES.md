# RDK OS · Falhas conhecidas e backlog do kernel

Este índice acompanha os critérios de maturidade do kernel antes da
homologação no PVE e da retomada do Desktop. O [relatório histórico
de bugs](docs/issues-history.md) guarda a análise anterior e seus
identificadores originais.

| Prioridade | Issue | Lacuna conhecida | Evidência para conclusão |
|---|---|---|---|
| Alta | [#10](https://github.com/rsdenck/rdk-os/issues/10) · Ciclo de vida e recursos | O exit limpa slots e recursos fixos, e a reutilização do slot agora recebe PID monotônico novo. Faltam alocação dinâmica e recuperação de páginas para processos U-mode. | Ciclos repetidos de criação e saída, sem reutilizar identidade, com limpeza verificada; ciclo de páginas segue pendente. |
| Resolvido | [#11](https://github.com/rsdenck/rdk-os/issues/11) · Capabilities IPC | ABI U-mode de delegação/revogação implementada com direitos estritamente atenuados, sem delegação transitiva; revogação remove cópias diretas e saída do concedente recolhe concessões. | QEMU prova deny sem direito, deny de escalada, transferência, uso real, revogação e negação do handle revogado; PID/handle inválidos também são recusados. `docs/capabilities.md`. |
| Resolvido | [#12](https://github.com/rsdenck/rdk-os/issues/12) · Supervisor init | Backoff monotônico exponencial e duas entradas de serviço supervisionadas pelo mesmo init. Orçamentos de restart independentes; exaustão não causa loop de restart e init permanece ativo. | QEMU prova três restarts (tentativas 1 e 2), dois eventos de exaustão, ping/pong, capability e init persistente; unidade Rust valida atrasos 1x/2x/4x e teto 64x. |
| Em andamento | [#13](https://github.com/rsdenck/rdk-os/issues/13) · Preempção e interrupções | CLINT já preempta tarefas U-mode sem yield em QEMU e a regressão de rede passa. Ainda faltam espera/wake de IPC e evidência de progresso de rede sob tráfego sustentado enquanto tarefas são preemptadas. | Tarefa sem yield é preemptada e IPC bloqueante, tráfego de rede e serviços continuam progredindo sob carga; validar também armazenamento. |
| Alta | [#14](https://github.com/rsdenck/rdk-os/issues/14) · Armazenamento | Falta o driver VirtIO Block e a validação do caminho de I/O persistente. | Leitura, escrita e persistência verificadas no QEMU, com regressões sem disco. |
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
continuidade do init. M006 já tem preempção CLINT inicial em QEMU; ainda
faltam espera/wake de IPC, carga concorrente sustentada, homologação no PVE e
validação das permissões ELF em um loader que aplique os flags dos segmentos.

## Progresso M006 — preempção CLINT

QEMU RV64 validou o comparador CLINT `mtime/mtimecmp` em M-mode. Uma tarefa
userspace intencionalmente infinita (sem syscall de yield) foi interrompida,
marcou `RDK:M006:TIMER:PREEMPT:OK` e permitiu que init, serviços e o ping/pong
IPC completassem. `./build.sh`, `./test-boot.sh 20`, os testes Rust do kernel e
workspace e `scripts/test-network.py` passaram. A prova de rede percorre DHCPv4,
TCP/UDP IPv4, NDP/UDP IPv6 link-local e PCIe/xHCI; falta executá-la sob tráfego
sustentado concorrente com a tarefa preemptiva. O escalonador ainda é
cooperativo em syscalls/yield, sem bloqueio/wake de IPC.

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
