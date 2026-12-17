# RDK OS - Contexto para agentes

## Estado atual (2026-12-14)
- **Marco atual:** M005 concluído; M006 em andamento. Em QEMU RV64, CLINT preempta U-mode, `IPC_RECV` bloqueia/acorda por endpoint e o timer mantém o polling VirtIO ativo com uma tarefa sem yield.
- **Branch:** `main` (remote `origin=https://github.com/rsdenck/rdk-os`)
- Validar repouso com `python3 scripts/test-idle.py --output-dir /tmp/idle`. Repetir `scripts/test-network.py` após `RDK_SPIN_STRESS=1 ./build.sh` e restaurar o build normal com `./build.sh`.
- **CI:** código `137f347` passou no run `49392180584`, incluindo o teste QEMU de VirtIO Block sem FLUSH. A revisão documental `ebac401` passou no run `49397207184`. Ambos incluem a matriz de recuperação e Aurora host.

## O que funciona
- Boot bare metal RISC-V 64-bit no QEMU virt (`-machine virt -cpu rv64 -bios none -kernel kernel.bin`).
- Marcador de sucesso: `RDK:BOOT:OK`.
- M006 usa bitmap físico de páginas de 4 KiB, blocos dinâmicos de 64 KiB e tabelas Sv39 inativas com devolução automática. Ver `docs/evidence/cpu-memory.md`.
- M4: `TrapFrame`/processos/handles (`kernel/src/proc.rs`), trap vector M-mode (`kernel/src/start.S`), init usuário (`kernel/src/init.S`/`init_bin.rs`) executa `write` e `exit` via `ecall`.
- M5 (base): `kernel/src/ipc.rs` com endpoints, ring buffer de até quatro mensagens por endpoint e validação por direitos; provas `RDK:M5:CAP:OK`, `RDK:M5:IPC:OK`, `RDK:M5:CAP:DENY:OK`, `RDK:M5:IPC:QUEUE:OK`.
- M5 (syscalls): `endpoint_create/send/recv` (10/11/12), `service_restart` (13), `cap_delegate` (14) e `cap_revoke` (15); direitos de grant são atenuados e o restart respeita backoff monotônico.
- M5 (supervisão): `kernel/src/service.rs` envia eventos IPC tipados ao init; backoff usa `rdtime`, tentativas e limites pertencem ao serviço. QEMU supervisiona dois serviços independentes, reconstrói processos/handles/endpoints, informa exaustões e mantém o init ativo.
- M006 (timer/IPC): CLINT no QEMU virt gera interrupção de máquina a cada 100.000 ticks; o trap preempta processo U-mode sem alterar seu PC. `IPC_RECV` bloqueia processos e mensagens os acordam. Polling VirtIO limitado roda pelo timer, permitindo rede mesmo sem syscalls de processos prontos.
- M006 (IRQ de dispositivos): PLIC M-mode em perfil fixo QEMU virt recebe IRQs de VirtIO Block e Net; o trap reconhece status e adia o serviço fora do handler. Storage IPC provou conclusão após IRQ em idle M-mode. Net passou regressão IPv4/IPv6. FDT, outros dispositivos, storm, SMP e hardware físico seguem pendentes. Ver `docs/evidence/m006-virtio-irq.md`.
- M5 (fluxo usuário): UART prova transferir uma capability, usá-la e depois receber negação após revogação; também valida handles/PIDs inválidos, cliente não supervisor e ping/pong após restart.

## Comandos
- Build: `./build.sh` (produz `kernel.bin`)
- Teste de boot: `./test-boot.sh 10` (ou `15`) 
- Log serial: `boot.log`
- CI logs: `gh run list --limit 5` / `gh run view <id> --log-failed`

## Decisões/armadilhas importantes
- **M-mode somente** (sem OpenSBI/SBI). CSRs de trap: `mepc/mcause/mtval/mstatus` (não S-mode).
- `mtvec` aponta para `trap_vector` em `kernel/src/start.S`; `trap_vector` salva em `TrapFrame` e chama `trap_handler(tf_ptr) -> tf_ptr`.
- `mscratch` guarda ponteiro do `TrapFrame` do processo atual; `0` = trap vindo do kernel.
- `context_restore` configura `mscratch`, restaura `mepc/mstatus` e faz `mret`. Para entrar em U-mode: `mstatus = MPIE|MPP=U` (`0x80`).
- **PMP** é reprogramado por processo em `user_mem.rs` com TOR: oito entradas para imagem RX ou ELF RX/R/RW, heap, guardas e stack RW. O kernel M-mode continua com acesso físico amplo.
- O linker mantém ELF LOAD RX, R e RW em segmentos separados; `build.sh` rejeita LOAD RWX ou a ausência de qualquer classe. `_start` zera o BSS antes de usar a stack. Após o build, `python3 scripts/test-elf-permissions.py --output-dir /tmp/elf-proof` valida os flags do ELF em firmware isolado. O boot normal valida cinco processos ELF em U-mode.
- **Endereço de carga (CRÍTICO):** QEMU `-bios none -kernel kernel.bin` (raw) carrega em `0x80000000`. O `linker.x` deve usar `0x80000000`. Se linkar em `0x80200000`, código PC-relativo pode "funcionar" mas jump tables/endereços absolutos quebram (sintoma: `illegal instruction`, `epc`/ponteiros com offset errado).
- Init de usuário é blob PC-relativo copiado para `0x80400000` (`USER_INIT_ADDR`), stack em `0x80410000`.
- `TrapFrame` mantém nomes `sepc/sstatus/stval/scause` por compat, mas carregam valores M-mode.

## Próximos passos (M006)
1. Investigar a latência concorrente do issue #13 com contadores causais de RX, fila da aplicação e TX. RX usa 128 descritores, mas spin stress ainda perdeu 742 de 1.024 datagramas em QEMU; o build normal recebeu todos. IRQs PLIC de VirtIO Net já foram provadas. Executar soak, saturação e implementar espera/wake de rede por evento.
2. Executar soak prolongado de pressão física e fragmentação em vários serviços, medindo CPU e recuperação (issue #10). A prova de dois restarts simultâneos já passou quatro boots QEMU.
3. Manter W^X do kernel durante operação normal sem conceder acesso U-mode aos segmentos do kernel.
4. Generalizar IRQ por FDT, validar tempestade/espúria, hotplug, SMP e carga prolongada de armazenamento (issue #14), depois homologar o ciclo completo em instância dedicada no PVE (issue #15).
5. Atualizar `ROADMAP.md`/`ISSUES.md` a cada validação; commitar e validar CI.

## Erros conhecidos / histórico
- Ver `fix.md` (CI SHA-256 checkout, pacote QEMU no Ubuntu 24.04+, bug de load address/jump table, remoção de co-author trailer).

## Histórico e publicação

- Versionar melhorias de código e documentação em commits focados, incluindo README e ROADMAP.
- Rodar as verificações aplicáveis antes de commitar e publicar os commits validados em `origin`. Registrar a revisão e o resultado no relato da entrega.
- Preservar os commits publicados. Em caso de regressão, vincular o issue e o commit de origem a um novo commit de correção ou reversão.
- GitHub Pages é proibido neste repositório: não habilitar o recurso nem adicionar actions/workflows para publicar por Pages. Distribuir por GitHub Releases e artifacts de CI.

## Evidências obrigatórias em todas as etapas

Aplicar a regra da seção 5 do ROADMAP.md a todo marco, tarefa e subentrega.
Exigir PoC funcional integrada, commit testado, reprodução, ambiente, evidências
preservadas, falhas/segurança/recuperação e limitações. Usar
`docs/evidence-template.md`. CI verde ou protótipo host não concluem integração
guest. Conclusões históricas precisam de revisão explícita das evidências.

## Armazenamento IPC assíncrono

Serviço no kernel com quatro sessões fixas, uma requisição pendente por sessão
e um DMA ativo. Timer processa begin/complete sem spin de I/O. Seleção circular,
montagem privada, QueueFull antes de acesso ao disco e direitos revalidados.
RDK_STORAGE_SELFTEST=1 habilita PoC destrutiva em disco descartável assinado;
script test-storage-ipc.py exige concorrência e recuperação por timeout.
Reset confirmado antes de reusar DMA, sem repetir escrita/flush incertos,
até três recuperações por boot. A suíte de recuperação cobre reset recusado e
orçamento esgotado. IRQ de dispositivo, abertura dinâmica de sessão, hotplug
e operação prolongada continuam pendentes.

`RDK_STORAGE_SOAK_SELFTEST=1 ./build.sh` configura o peer para 1.024 leituras
por guest por padrão. `RDK_STORAGE_SOAK_ROUNDS` aceita 1.024 ou 10.000.
`scripts/test-storage-ipc.py --timeout-seconds N` executa dois boots na mesma
imagem descartável, valida persistência e registra a CPU do processo QEMU no
host em arquivos `.cpu.txt`. A CI usa 1.024 leituras; a prova local de 10.000
leituras por guest está em `docs/evidence/m006-storage-ipc-soak-10000.md`.

## Suíte de recuperação

`RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh` +
`python3 scripts/test-storage-recovery.py --output-dir /tmp/recovery-proof`
executam testes destrutivos apenas em disco descartável assinado. Verificam
revogação, cancelamento/saída de cliente, conclusão inválida, timeout de
escrita/flush sem replay, reset recusado e orçamento terminal offline.
Harness chama o poll real durante boot; a suíte storage-selftest separada
exercita concorrência de clientes U-mode. Nunca confundir esses ambientes.

## Regra de escrita obrigatória

É proibido usar travessões em textos, títulos, código e comentários.
Usar dois pontos, vírgulas, parênteses ou frases separadas. Essa regra vale
para README, documentação, mensagens e novas alterações de código.

## Referência visual obrigatória do Aurora

`graf/SISTEMA_GRAFICO.md`, a galeria e `graf/Aurora` são a referência visual
canônica fornecida pelo usuário. Preservar composição, geometria, dock fixo
e ícone. Dois temas iniciais obrigatórios: Original e Laranja; seleção em
Preferências. Alterações de integração precisam preservar essa referência.
Execução QML/Qt e serviços de host não demonstram integração gráfica guest.

## MOUS como IA controladora

A direção oficial é MOUS como plano de controle nativo do RDK OS, não apenas
cliente do filesystem. Usuário escolhe provedor/modelo e mecanismo oficial
de autenticação suportado; manifesto técnico descreve kernel, RDKFS, serviços,
drivers, operações e autoridade. Runtime local coordena execução e resultados.
Referência: MOUS_CONTROL_PLANE.md. Não apresentar login universal, prompt
legado fixo ou simulação como controle nativo comprovado.

## RDK PROTO

Protocolo nativo planejado entre servidores RDK OS, referência rsdenck/rdk-proto.
Plano em RDK_PROTO.md; referência Go usa nome interno RS Protocol. Fixar revisão
e perfil antes do porte Rust. IPC local e protocolo remoto são camadas distintas.
Baseline 3b78d759 falha no teste global; issue #23. Criptografia própria sem
auditoria e link sem identidade isoladamente não comprovam segurança nativa.
