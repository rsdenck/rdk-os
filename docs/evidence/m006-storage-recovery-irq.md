# M006, recuperação de armazenamento seguida por conclusão IRQ

- Marco / tarefa: M006, integração entre matriz de recuperação de storage e caminho IRQ adiado
- Estado: Oito boots locais QEMU RV64 passaram; CI pendente
- Escopo e dependências: serviço IPC de armazenamento, VirtIO Block, PLIC, timer e scheduler single-hart
- Commit completo testado: alteração local ainda não commitada
- Data da execução: 2026-12-17
- Ambiente: guest `rdk-kernel` em QEMU virt RV64, 256 MiB, um hart
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22; kernel SHA-256 `72f769f005aa31652dbf8c7d65fb9f938c9963101159b29508417622af6d7c39`; oito UARTs normalizadas com SHA-256 `1915b211194da104b27b041650acaf59dafa95e89ef4d32b3a60ed9a94244bbb` cada, checksums em `m006-storage-recovery-irq/`
- Serviços reais utilizados e mocks existentes: serviço IPC e driver VirtIO Block do guest; falhas da matriz são injetadas no driver

## Prova de conceito funcional

O perfil `storage-recovery-irq-selftest` mantém notificações VirtIO mascaradas
enquanto a matriz determinística de falhas chama o poll diretamente em M-mode.
Após todos os cenários, o perfil habilita o PLIC e as notificações da fila.
O harness aguarda uma requisição ativa do cliente storage peer, a interrupção
real reconhecida no trap e a conclusão pelo poll adiado. Cada boot usa um disco
raw descartável assinado.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Matriz de recuperação | Revogação, cancelamento, cliente encerrado, completions inválidas, timeout sem replay, orçamento esgotado e reset recusado | Todos os marcadores da suíte passaram em oito discos independentes | `recovery-suite-01.uart` até `recovery-suite-08.uart` | Sim |
| IRQ depois da matriz | O trap recebe IRQ com operação ativa, marca o evento e o poll adiado conclui a operação | `RDK:M006:STORAGE:IRQ:DEFERRED_POLL:OK` em oito boots | UARTs e `uart.sha256` | Sim |
| Cliente runtime concorrente | Cliente peer termina todas as leituras IPC | `RDK:STORAGE:PEER:CONCURRENT:OK` em oito boots | UARTs | Sim |
| Regressão do perfil anterior | Matriz de recuperação somente polling continua funcional | Um boot de `storage-recovery-selftest` passou | resultado local da execução | Sim |
| Regressão normal | Build e boot normais, testes unitários sem regressão | Boot normal passou; 19 testes Rust passaram | saída local da validação | Sim |

Reprodução:

```text
RDK_STORAGE_RECOVERY_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_STORAGE_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-recovery.py --output-dir /tmp/m006-storage-recovery-irq --repeat 8
RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh
KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-recovery.py --output-dir /tmp/m006-storage-recovery-poll --repeat 1
./build.sh
./test-boot.sh 10
cargo test --locked -p rdk-kernel --quiet
```

## Falhas, segurança e recuperação

Uma primeira variante deixou notificações abertas durante a matriz, que roda
antes de habilitar interrupções globais. A fila produziu timeout e panic na
prova de revogação ativa. Essa variante foi rejeitada. O perfil final conserva
polling determinístico durante a matriz e só habilita IRQ para o tráfego runtime
posterior. O evento de aceite só é registrado se o trap observa uma IRQ com uma
operação DMA ativa. Escritas e flushes incertos continuam sem replay.

## Limitações e decisão

- As falhas injetadas da matriz ainda são concluídas pelo poll em boot M-mode. A prova IRQ valida a operação runtime que segue a matriz, não cada falha injetada pelo caminho IRQ.
- Evidência restrita a QEMU virt, PLIC M-mode e um hart. Não prova storm, hotplug, SMP, outros controladores nem hardware/PVE.
- M006 e issues #13/#14 seguem abertos. CI completa e artefatos do runner ainda devem confirmar a revisão.
- Decisão: subentrega integrada validada localmente, sem concluir armazenamento nem M006.
