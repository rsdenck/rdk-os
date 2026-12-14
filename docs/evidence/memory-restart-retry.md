# M006, adiamento do reinício após falta de memória

Data: 14/12/2026. Ambiente de teste unitário host e QEMU virt RV64.

## Mudança

O supervisor do kernel passa a manter o serviço registrado e pendente quando
não consegue alocar o processo substituto. O caminho aplica backoff e não
consome o orçamento de reinícios até a criação do processo e a reconstrução
dos handles serem concluídas. Falhas de estado inválido continuam terminais.

## Reprodução e resultado

```bash
cargo test --locked -p rdk-kernel
./build.sh
LOG_FILE=/tmp/oom-retry.uart ./test-boot.sh 10
```

O teste unitário simula a falha entre `request_restart` e a alocação. Confirma
que o registro permanece ativo, a notificação fica pendente, o contador de
reinícios permanece zero, o backoff é respeitado e uma nova tentativa recebe
o mesmo número de tentativa. Os 13 testes Rust passaram. Build e boot normal
em QEMU RV64 passaram, incluindo a supervisão e o reinício já existente.

## Limitações

A falha de memória do teste é simulada no estado do supervisor. A execução
QEMU comum não injeta OOM no alocador físico, portanto ainda não prova a
recuperação real do serviço após liberar páginas. O estado pendente poderá
ser tentado novamente quando o init solicitar o reinício após o backoff.
A validação do guest sob OOM continua obrigatória para fechar esse critério.
