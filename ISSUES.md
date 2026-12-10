# RDK OS · Falhas conhecidas e backlog do kernel

Este índice acompanha os critérios de maturidade do kernel antes da
homologação no PVE e da retomada do Desktop. O [relatório histórico
de bugs](docs/issues-history.md) guarda a análise anterior e seus
identificadores originais.

| Prioridade | Issue | Lacuna conhecida | Evidência para conclusão |
|---|---|---|---|
| Alta | [#10](https://github.com/rsdenck/rdk-os/issues/10) · Ciclo de vida e recursos | A alocação não recupera páginas individuais. O exit ainda precisa liberar memória e recursos IPC. | Ciclos repetidos de criação e saída com reutilização e limpeza verificadas. |
| Alta | [#11](https://github.com/rsdenck/rdk-os/issues/11) · Capabilities IPC | Delegação e revogação ainda precisam de uma ABI acessível em modo usuário. | Transferência autorizada, negação e revogação provadas em U-mode. |
| Alta | [#12](https://github.com/rsdenck/rdk-os/issues/12) · Supervisor init | O escalonador pode avançar após a falha de um processo. Falta o init detectar a falha e recuperar o serviço. | Cliente volta a receber respostas IPC após falha e reinício supervisionados. |
| Alta | [#13](https://github.com/rsdenck/rdk-os/issues/13) · Preempção e interrupções | A execução de processos depende de cooperação. O runtime de rede usa polling. | Tarefa sem yield é preemptada e IPC e rede continuam avançando. |
| Alta | [#14](https://github.com/rsdenck/rdk-os/issues/14) · Armazenamento | Falta o driver VirtIO Block e a validação do caminho de I/O persistente. | Leitura, escrita e persistência verificadas no QEMU, com regressões sem disco. |
| Homologação | [#15](https://github.com/rsdenck/rdk-os/issues/15) · PVE | O cenário dedicado de homologação ainda precisa passar pelo ciclo completo. | Artefato identificado, UART e resultados de boot, operação, reinício e parada anexados ao issue. |

## Evidência local

A revisão de desenvolvimento `e049621` passou no build e nas provas
QEMU RV64 de boot, IPC, isolamento PMP, TCP/UDP, DHCPv4, IPv6 link-local
e descoberta xHCI. As falhas provocadas de leitura entre processos,
escrita em código e execução na stack fazem parte do teste de contenção.
O teste passa quando o kernel encerra os processos de prova e os demais
concluem o ping/pong. A homologação no PVE segue o issue [#15](https://github.com/rsdenck/rdk-os/issues/15).
