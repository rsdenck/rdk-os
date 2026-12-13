# Serviço de armazenamento IPC (v0 experimental)

Serviço residente no kernel, executado sincronamente durante IPC_SEND no único
hart. O kernel cria uma sessão privada para o cliente CLI de prova; não existe
API pública de descoberta/abertura de sessão ainda. O serviço não é processo
userspace supervisionado. O remetente e os direitos vêm da tabela de handles
validada na syscall, nunca do payload. Sem direito Send o envio é recusado;
leitura exige Read, escrita/flush exigem Write. A sessão atual só concede Read.

Pedido: exatamente 16 bytes. Byte 0: 1=read, 2=write, 3=flush. Bytes 1..7
reservados e zerados. Bytes 8..15: setor u64 little endian. Flush exige setor 0.
Resposta: um byte de status em erro, ou 81 bytes em leitura bem-sucedida:
status zero, pedido original (16 bytes), primeiros 64 bytes do setor (64 bytes).
DMA lê um setor de 512 bytes para buffer privado do kernel.

Status: 0 sucesso, 1 direito ausente, 2 formato inválido, 3 operação ainda não
exposta pelo serviço, 4 dispositivo indisponível, 5 limite do disco, 6 erro I/O.
A fila tem uma resposta: se não consumida, novo pedido recebe QueueFull antes
de I/O. O cliente recebe pela syscall IPC_RECV. A sessão verifica PID e endpoint.
Escrita e flush já existem no transporte, mas sua exposição pelo serviço depende
de protocolo de transferência de dados e capabilities delimitadas por volume.

Limitações: I/O síncrono bloqueia o hart até conclusão/timeout (até 2 s), sem IRQ,
sem concorrência, VFS, cancelamento ou recuperação. A imagem block-selftest
mantém a prova destrutiva separada e informa dispositivo indisponível ao serviço.
