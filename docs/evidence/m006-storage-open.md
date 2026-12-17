# M006, abertura segura de sessão de armazenamento

- Marco / tarefa: M006, falhas de capacidade no serviço IPC de armazenamento
- Estado: Implementado e validado parcialmente em host, guest QEMU e CI
- Escopo e dependências: kernel, tabela de processos, endpoints IPC e serviço de armazenamento
- Commits completos testados: `c1824ba` altera o contrato e `4b179a7` atualiza os chamadores do perfil de recuperação
- Data da execução: 2026-12-16
- Ambiente: testes Rust no host e guest RV64 em QEMU virt
- Plataforma, versões, configuração e artefatos: build normal, sem disco de escrita; log de boot `boot.log`
- Serviços reais utilizados e mocks existentes: inicialização normal cria duas sessões IPC de armazenamento; teste host exercita seleção de slot

## Prova de conceito funcional

`storage_service::open` agora retorna erros tipados se os slots estiverem
ocupados, o cliente não existir, o IPC não conseguir criar um endpoint ou a
tabela de handles estiver cheia. A falha ao instalar o handle fecha o endpoint
recém criado antes de retornar, evitando vazamento de endpoint. A capacidade
continua limitada a quatro sessões.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Seleção do primeiro slot e de slot livre após ocupação | Primeiro índice livre escolhido e `None` quando todos ocupados | Teste `session_capacity_exhaustion_is_reported_without_overflow` passou | saída de `cargo test --locked -p rdk-kernel` | Sim |
| Integração do caminho de abertura | Guest inicializa duas sessões de armazenamento sem panic | `./test-boot.sh 10` passou com `RDK:BOOT:OK` e `RDK:M006:IDLE:OK` | `boot.log` | Sim |
| Abertura com capacidade realmente esgotada no guest | Retorno de `SessionsFull`, sem panic | Não executado | Pendente | Não |
| Falha de criação de endpoint e tabela de handles cheia | Erro tipado e rollback do endpoint | Não injetado no guest | Pendente | Não |

Comandos executados:

```text
cargo test --locked -p rdk-kernel
./build.sh
./test-boot.sh 10
RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh
KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-recovery.py --output-dir /tmp/m006-open-recovery --repeat 8
```

## Falhas, segurança e recuperação

A abertura não usa `expect` em recursos finitos. Se o endpoint for criado e a
inserção do handle falhar, o endpoint é fechado antes da resposta de erro. A
execução é serializada no hart do kernel, portanto não há disputa entre a
reserva do slot e a instalação do handle no perfil atual.

## Limitações e decisão

- O limite de quatro sessões permanece fixo. A API ainda não é pública e não
  há abertura dinâmica de sessões por clientes do sistema.
- O caminho de rollback e os erros de capacidade foram compilados, mas não
  receberam injeção funcional no guest. O issue #14 segue aberto.
- Oito repetições da suíte de recuperação passaram em QEMU RV64 com disco
  descartável. UART e hash estão em `recovery/`.
- A CI `49948296937` revelou os dois chamadores desatualizados do perfil de
  recuperação antes de executar a suíte. Eles foram corrigidos em `4b179a7`;
  oito repetições passaram localmente e a CI completa
  [49949775503](https://github.com/rsdenck/rdk-os/actions/runs/49949775503)
  passou nos jobs Rust, RV64, AArch64 e Aurora host.
- Decisão: melhoria parcial de robustez, não conclui a pendência de sessões
  dinâmicas nem o M006.
