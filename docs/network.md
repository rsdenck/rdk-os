# Rede nativa do RDK OS

O convidado QEMU RV64 executa Ethernet, ARP, IPv4, DHCPv4, TCP e UDP em
Rust `no_std`. A pilha também configura um endereço IPv6 link-local
derivado do MAC e responde à descoberta de vizinhos.

| Camada | Implementação |
| --- | --- |
| Dispositivo | VirtIO MMIO moderno no QEMU virt, anéis DMA RX/TX e buffers fixos |
| Rede e transporte | smoltcp, rota IPv4 via DHCP e sockets TCP/UDP |
| Aplicativo | Echo de diagnóstico em Rust, porta 47030 com UDP e até quatro sessões TCP |
| Host | QEMU user networking com DHCP e redirecionamento restrito a 127.0.0.1 |

O aplicativo usa os sockets e permanece independente dos registradores
VirtIO. O kernel inicializa a rede antes de entrar em modo usuário. O driver
processa lotes limitados nas syscalls e no timer CLINT, inclusive quando
o init está bloqueado e o escalonador aguarda interrupções.
O boot sem dispositivo VirtIO mantém o caminho de espera do escalonador.

## Validação

```bash
./build.sh
./test-boot.sh 10
python3 scripts/test-network.py
RDK_SPIN_STRESS=1 ./build.sh
python3 scripts/test-network.py --serial-log /tmp/stress.uart
grep -F RDK:M006:SPIN:STRESS /tmp/stress.uart
./build.sh
```

No boot comum, a tarefa sem yield termina após comprovar a preempção.
O segundo build mantém a tarefa ativa durante a regressão de rede.

O teste de rede confirma pela UART que a rede foi processada em um
trap de usuário antes do fim do fluxo IPC. Também aguarda DHCP e verifica
datagramas binários, fluxos de 8 KiB, fechamento TCP por FIN, reconexão e
sessões sobrepostas em IPv4. Uma segunda instância usa Ethernet virtual
para verificar descoberta de vizinhos e echo UDP em IPv6 link-local.
Essa instância inclui um controlador PCIe xHCI para validar a descoberta
e a leitura dos registradores de capacidade do `rdk-usb`.
O script encerra as instâncias ao terminar.

Para abrir uma instância interativa com rede:

```bash
./run-qemu.sh --network
```

Use `RDK_ECHO_HOST_PORT` para escolher outra porta TCP e UDP no host.
A porta do convidado continua sendo 47030.

## Etapas pendentes

- Usar interrupções VirtIO para reduzir o polling periódico no repouso.
- Fornecer sockets por uma ABI mediada por capabilities e executar
  aplicativos Rust independentes em modo usuário.
- Validar TCP em IPv6 e adicionar autoconfiguração IPv6 global, DNS,
  firewall e testes de fragmentação, perda e retransmissão.
- Integrar clientes nativos ao Aurora e validar os transportes
  autenticados previstos para acesso remoto.

## Estado da rede no Aurora

```bash
python3 scripts/test-network.py --serial-log /tmp/rdk-network.uart
./prototypes/aurora-qml/host/test-bridge.sh /tmp/rdk-network.uart
```

A Visão geral exibe o estado DHCP registrado na UART, por meio do
arquivo `kernel.status.json`. Logs sem marcadores de rede aparecem como
“Sem dados de rede”. A captura é produzida pelo Aurora no host Qt.
