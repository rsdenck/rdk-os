# M006, esgotamento seguro de sessões IPC de armazenamento

- Marco / tarefa: M006, abertura e limite de sessões do serviço de armazenamento
- Estado: Validado localmente no guest QEMU; CI apontou e está recebendo correção no caminho do kernel de teste
- Escopo e dependências: processo, handles, IPC e serviço kernel de armazenamento
- Commit do teste: `4dead48`; CI `49955795594` identificou falha no harness, não na PoC
- Data da execução: 2026-12-16
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`
- Plataforma, versões, configuração e artefatos: 256 MiB, um hart, sem rede, SHA-256 do kernel no arquivo `m006-storage-session-open/kernel.sha256`; SHA-256 da UART `29bfb4f894647e6f5f6574d09015bd8e320831ea753a8658d52601e760e55726`
- Serviços reais utilizados e mocks existentes: serviço IPC de armazenamento do kernel; handles e processos do guest

## Prova de conceito funcional

O perfil `storage-session-selftest` preenche os quatro slots de sessão, tenta
abrir uma quinta e exige `OpenError::SessionsFull` sem panic. Depois libera os
dois slots temporários, enche a tabela de handles de outro processo e tenta
abrir uma sessão. O serviço retorna `HandleTableFull`; a contagem de endpoints
antes e depois precisa ser igual, demonstrando o rollback do endpoint criado.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Pool de quatro sessões esgotado | Quinta abertura retorna erro tipado e o kernel continua | `RDK:M006:STORAGE:SESSIONS:FULL:SAFE:OK`, seguido por `RDK:BOOT:OK` | `m006-storage-session-open/session-open.uart` | Sim |
| Tabela de handles esgotada | Retorno `HandleTableFull` e endpoint revertido | `RDK:M006:STORAGE:SESSIONS:ROLLBACK:OK`; contagem de endpoints permaneceu igual | `m006-storage-session-open/session-open.uart` | Sim |
| Regressão normal | Build normal e boot seguem funcionais | `./build.sh` e `./test-boot.sh 10` passaram após o perfil de autoteste | `boot.log` local | Sim |
| Testes de unidade | Regressão do kernel permanece verde | 19 testes passaram | saída `cargo test --locked -p rdk-kernel --quiet` | Sim |

Comandos de reprodução:

```text
RDK_STORAGE_SESSION_SELFTEST=1 ./build.sh
./test-boot.sh 10
grep -Fq 'RDK:M006:STORAGE:SESSIONS:FULL:SAFE:OK' boot.log
grep -Fq 'RDK:M006:STORAGE:SESSIONS:ROLLBACK:OK' boot.log
./build.sh
./test-boot.sh 10
cargo test --locked -p rdk-kernel --quiet
```

## Falhas, segurança e recuperação

O teste confirma que exaustão previsível de recursos retorna erro sem derrubar
o kernel. A abertura que não consegue instalar o handle fecha o endpoint
recém criado. Os processos temporários são encerrados e suas sessões são
limpas antes de continuar o boot.

## Limitações e decisão

- A capacidade continua limitada a quatro sessões. A abertura pública e a
  alocação dinâmica continuam pendentes.
- O teste exercita a capacidade e rollback no perfil QEMU, mas não cobre SMP,
  hotplug nem concorrência entre harts.
- O primeiro CI executou o kernel de release empacotado por causa da variável
  `KERNEL_BIN` definida no job, em vez do binário especializado recém-compilado.
  A etapa agora seleciona explicitamente `kernel.bin`; a revisão corrigida ainda
  precisa passar no CI.
- Decisão: subentrega validada localmente, M006 e issue #14 permanecem abertos.
