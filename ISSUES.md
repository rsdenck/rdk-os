# RDK OS · Falhas conhecidas e backlog do kernel

Este índice acompanha os critérios de maturidade do kernel antes da
homologação no PVE e da retomada do Desktop. O [relatório histórico
de bugs](docs/issues-history.md) guarda a análise anterior e seus
identificadores originais.

| Prioridade | Issue | Lacuna conhecida | Evidência para conclusão |
|---|---|---|---|
| Alta | [#10](https://github.com/rsdenck/rdk-os/issues/10) · Ciclo de vida e recursos | O exit limpa slots e recursos fixos, e a reutilização do slot agora recebe PID monotônico novo. Faltam alocação dinâmica e recuperação de páginas para processos U-mode. | Ciclos repetidos de criação e saída, sem reutilizar identidade, com limpeza verificada; ciclo de páginas segue pendente. |
| Alta | [#11](https://github.com/rsdenck/rdk-os/issues/11) · Capabilities IPC | Delegação e revogação ainda precisam de uma ABI acessível em modo usuário. | Transferência autorizada, negação e revogação provadas em U-mode. |
| Alta | [#12](https://github.com/rsdenck/rdk-os/issues/12) · Supervisor init | Init userspace recebe eventos IPC tipados, autoriza uma tentativa de restart por syscall protegida e permanece ativo; uma segunda falha gera evento explícito de orçamento esgotado sem reinício automático. Supervisão simultânea de múltiplos serviços e backoff ainda não foram validados. | QEMU prova fault → restart autorizado → novo PID → ping/pong → segundo fault → evento de exaustão, sem restart ilimitado e com init ainda ativo. Para concluir, validar política de backoff e dois serviços supervisionados. |
| Alta | [#13](https://github.com/rsdenck/rdk-os/issues/13) · Preempção e interrupções | A execução de processos depende de cooperação. O runtime de rede usa polling. | Tarefa sem yield é preemptada e IPC e rede continuam avançando. |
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
