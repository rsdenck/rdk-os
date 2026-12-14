# M006 | Permissões ELF efetivas em RV64

Código testado em 2026-12-14 na revisão
`56a791dba280baa22f5d5867794a2af39ea4ee882df9c1660ee404cf3d7bcde8`.
Validação local aprovada para o perfil estático descrito abaixo. Host Linux,
Rust 1.97.1, QEMU 7.2.22 virt, RV64, 256 MiB, um hart. O [registro do ambiente](elf-permissions/environment.txt)
contém SHA-256 do kernel ELF e do firmware e a tabela de segmentos.
O SHA-256 do raw foi `74919df2426c374979968df3abacc650952fc4dfdd8f0f7b835419fc4b1179d2`.

## Reprodução

Na raiz do repositório, com o toolchain RV64, llvm-tools-preview, binutils
RISC-V, Python 3 e QEMU instalados, use um diretório temporário novo.

```sh
cargo test --locked -p rdk-kernel
./build.sh
proof_dir="$(mktemp -d)"
./scripts/package-release.sh kernel "$proof_dir" m006
tar -xzf "$proof_dir/rdk-os-m006-qemu-rv64.tar.gz" -C "$proof_dir"
elf="$proof_dir/rdk-os-m006-qemu-rv64/rdk-kernel.elf"
python3 scripts/test-elf-permissions.py --elf "$elf" --output-dir "$proof_dir/results"
LOG_FILE="$proof_dir/raw.uart" ./test-boot.sh 10
KERNEL_BIN="$elf" LOG_FILE="$proof_dir/elf.uart" ./test-boot.sh 20
python3 scripts/test-network.py --serial-log "$proof_dir/network.uart"
RDK_STORAGE_SELFTEST=1 ./build.sh
python3 scripts/test-storage-ipc.py --output-dir "$proof_dir/ipc"
RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-storage-recovery.py --output-dir "$proof_dir/recovery"
./build.sh
```

Os scripts removem imagens de disco e entradas temporárias. O diretório
de provas fica disponível para arquivamento e pode ser removido depois.
A CI guarda o binário do loader e os logs por caso em `elf-proof` e os
dois boots em `rdk-boot-logs`.

## Firmware de validação

O QEMU coloca uma cópia do arquivo em RAM a partir de `0x82000000`,
precedida pelo tamanho. O firmware em `0x81000000` usa o mesmo leitor
Rust que o kernel. Aceita ELF64 little endian ET_EXEC RISC-V com entrada
na base, três PT_LOAD RX, R e RW em ordem, identidade física e virtual,
páginas de 4096 bytes contíguas após arredondamento e limites exclusivos.
A imagem do kernel deve caber entre `0x80000000` e `0x80400000`.

Após validar a tabela, o firmware preenche a BSS com 0xA5, limpa os
destinos, copia os bytes, converte os flags em direitos PMP TOR e trava
as entradas até reset. Verifica a leitura de volta dos direitos e executa
instruções reais. Cada negação exige mcause, mtval e mepc exatos antes
de retornar com mret. Um trap inesperado ou timeout reprova o teste.

| Critério | Observação | Evidência |
|---|---|---|
| Leitura RX/R/RW e BSS | Todos os bytes conferidos e caudas zeradas | [UART](elf-permissions/kernel.uart) |
| Executar RX e gravar RW | Retorno comprimido executado no RX original. Escrita, leitura e restauração no início e fim de RW | [UART](elf-permissions/kernel.uart) |
| Negar escrita RX e R | Causa 7 em 0x80000000 e 0x8001c000 | [UART](elf-permissions/kernel.uart) |
| Negar execução R e RW | Causa 1 em 0x8001c000 e 0x80037000 | [UART](elf-permissions/kernel.uart) |
| Rejeitar entradas inválidas antes da cópia | 13 de 13 recusadas, inclusive RWX, sobreposição, overflow e truncamento | [UARTs por caso](elf-permissions/) |

## Processos no rdk-kernel e regressões

Nos boots [raw](elf-permissions/raw.uart) e [ELF](elf-permissions/boot.uart)
cinco processos carregados pelo kernel cederam a CPU, leram RX e R,
somaram 40 e 2 em RW, verificaram BSS e negação de destino IPC em R.
O heap aceitou sete páginas e rejeitou oito. O escalonador restaurou PMP
e cada processo executou um acesso proibido.

| Acesso | Causa | Endereço observado |
|---|---|---|
| Gravar RX | 7 | 0x80780000 |
| Gravar R | 7 | 0x80791000 |
| Executar R | 1 | 0x807a1000 |
| Executar RW | 1 | 0x807b2000 |
| Ler o kernel | 5 | 0x80000000 |

O kernel encerrou os cinco processos. IPC, preempção e init continuaram.
Passaram 11 testes Rust e [rede](elf-permissions/network.uart) com 298
respostas UDP e quatro sessões TCP. VirtIO Block em disco descartável
passou em [escrita e flush](elf-permissions/storage.uart), [reinício](elf-permissions/restart.uart)
e [recuperação com falhas injetadas](elf-permissions/recovery.uart).
As UARTs de boot e regressão foram normalizadas para LF.

## Decisão e limites

A prova cobre permissões em firmware M-mode isolado e ELFs de usuário
embutidos no boot. O firmware termina antes de iniciar o kernel, porque
as entradas travadas também concederiam acesso a U-mode. O boot direto
continua com acesso amplo em M-mode. A proteção permanente está no
[issue 24](https://github.com/rsdenck/rdk-os/issues/24). Não houve validação
de hardware físico, SMP, ligação dinâmica ou execução de arquivos externos.
O M006 continua aberto.
