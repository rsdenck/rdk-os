# Serviço de armazenamento IPC v1 experimental

Serviço residente no kernel, síncrono em IPC_SEND no único hart. Sessão privada
para o cliente U-mode de prova, com PID e direitos obtidos da tabela de handles.
DMA permanece privado no kernel. Endpoint tem uma resposta pendente; novo
pedido retorna QueueFull antes de I/O até consumir a resposta com IPC_RECV.

Pedido tem header de 16 bytes: byte 0 operação, byte 1 fragmento 0..7,
bytes 2..7 zero e setor u64 little endian em 8..15.

- Read (1): retorna header e 64 bytes do fragmento selecionado. Oito pedidos
  transferem o setor completo de 512 bytes. Cada pedido lê novamente o setor;
  não há garantia de snapshot entre pedidos concorrentes.
- Stage (4): header + exatamente 64 bytes. Exige Write. Os oito fragmentos
  montam um setor no kernel; mudar setor descarta a montagem anterior.
- Commit (2): exige Write, fragmento zero e montagem completa do mesmo setor.
  Consome e apaga a montagem antes de enviar a escrita ao dispositivo.
- Flush (3): exige Write, fragmento zero e setor zero; aguarda flush do driver.

Resposta: um byte de status ou 81 bytes para read (status, header, 64 dados).
Status: 0 sucesso, 1 direito ausente, 2 formato inválido, 4 indisponível,
5 limite do disco, 6 erro I/O, 7 montagem incompleta/setor diferente.
Commit não implica flush. Erro/timeout de escrita não autoriza repetição
automática: a operação pode ter efeito incerto. Nova montagem é necessária.

Build normal concede apenas Read. RDK_STORAGE_SELFTEST=1 concede uma capability
adicional Write ao cliente de prova. Essa imagem é exclusivamente para disco
raw descartável com assinatura RDK-BLOCK-TEST-v1 no setor zero, conferida pelo
cliente antes de escrever setor 1. Não usar em produção.

Limitações: sessão única fixa, sem abertura pública, limites por volume, IRQ,
concorrência ou recuperação. I/O pode bloquear o hart por até 2 s. O driver
poisonado após timeout mantém buffers DMA reservados. VFS e escrita atômica de
sistema de arquivos continuam pendentes. Ver docs/evidence/storage-ipc-rw.md.

## Execução assíncrona e concorrência (v2)

Esta seção substitui as descrições de execução síncrona acima. IPC_SEND copia
o pedido para a sessão e retorna aceitação; o resultado chega depois por
IPC_RECV, que bloqueia/acorda o cliente. O timer processa no máximo uma
conclusão e um pedido novo por passagem, sem loop de espera pelo dispositivo.

Há quatro slots fixos de sessão, montagem de setor privada por sessão e uma
operação pendente por sessão. A sessão tem reserva da única resposta: pedido
pendente, DMA ativo ou resposta não consumida causam QueueFull. Seleção circular
entre sessões prontas evita monopolização. O dispositivo mantém um DMA ativo;
a concorrência entre clientes é multiplexada, sem paralelismo de comandos de
hardware. Ordem por sessão é preservada. Flush é serializado no dispositivo.

A abertura interna retorna erro tipado para cliente inexistente, slots cheios,
falta de endpoint ou tabela de handles cheia. Se o endpoint for criado e a
instalação do handle falhar, o endpoint é fechado antes do retorno. O limite de
quatro slots permanece fixo, e a abertura dinâmica por clientes ainda não foi
implementada. O perfil QEMU também preenche os quatro slots e verifica a
negação da quinta abertura, além do rollback ao esgotar handles. Ver
[evidência de abertura básica](evidence/m006-storage-open.md) e
[prova de capacidade no guest](evidence/m006-storage-session-open.md).

Os direitos são conferidos novamente ao retirar o pedido da fila e antes de
entregar dados da leitura. As capabilities continuam ligadas ao PID e endpoint.

Timeout de 2 segundos ou conclusão inválida gera erro e reset. A arena DMA só
é reutilizada após confirmação do status zero do dispositivo. Cada recuperação
apaga montagens parciais e nunca repete escrita/flush de resultado incerto.
Status 8 representa resultado incerto de escrita/flush; status 6 erro de leitura.
Após três tentativas de reset por boot, ou se reset falhar, o serviço permanece
offline e novos pedidos recebem status 4. Não há repetição automática de I/O.

Limites atuais: único hart, progresso por polling no timer (sem IRQ VirtIO),
slots configurados no boot, sem hotplug nem API pública para abrir/fechar
sessões. Não há failover ou garantia contra dispositivo DMA hostil. O caminho
reset recusado, orçamento esgotado e revogação durante DMA ainda precisam de
injeção de falhas específica. A prova atual cobre timeout de leitura, reset
bem-sucedido, concorrência, contrapressão e persistência. Essas limitações
impedem declarar recuperação completa de todos os modos de falha.

## Política de recuperação validada (suíte de falhas)

A suíte `RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh` executa o mesmo serviço e
transporte DMA com um disco descartável assinado. Ela injeta falhas de observação
de conclusão e de confirmação de reset; não altera o disco do usuário.

- Revogação na fila impede publicação de DMA. Revogação após publicação impede
  entrega de dados; não desfaz uma escrita já enviada. Resultado de escrita ou
  flush nessa situação é tratado como incerto (status 8).
- Saída do cliente cancela pedidos ainda enfileirados, apaga a montagem e fecha
  somente seu endpoint. Se houver DMA em voo, o slot fica retido até conclusão
  ou reset; a resposta não é enviada a outro processo. O endpoint é coletado
  depois da remoção dos handles pelo ciclo de vida do processo.
- Conclusão malformada é recusada antes da entrega e exige reset confirmado.
- Timeout de escrita ou flush não é repetido. A montagem é consumida e descartada.
  O cliente deve reconciliar o estado antes de decidir uma nova operação.
- O orçamento é de três recuperações por boot. Depois disso, novos pedidos e
  pedidos já enfileirados terminam com indisponibilidade. Reset recusado mantém
  DMA reservado e serviço offline; não há reativação automática insegura.
- Logs UART incluem causa, operação e número de recuperações. Causas do driver:
  0 unsupported, 1 read-only, 2 bounds, 3 timeout, 4 device, 5 invalid completion,
  6 busy. O resultado funcional continua no status IPC.

Na suíte de falhas, o harness interno chama o mesmo poll do serviço durante o
boot e usa identidades/handles reais do kernel. A suíte assíncrona separada
valida os clientes U-mode sob timer. As reposições de orçamento e reativação
manual do dispositivo na suíte são exclusivas do harness de teste; produção
permanece offline depois da falha terminal.

Limites de homologação: matriz validada em QEMU RV64, um hart e VirtIO MMIO.
Faltam homologação em hardware/PVE, interrupções VirtIO, hotplug e SMP. Não há
prova de proteção contra DMA hostil nem durabilidade diante de energia física.
A suíte cobre os modos definidos acima, sem representar todos os defeitos
possíveis de dispositivos. Administração de reset e consulta de saúde por IPC
continuam no backlog. Ver docs/evidence/storage-recovery.md.
