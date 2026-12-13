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
