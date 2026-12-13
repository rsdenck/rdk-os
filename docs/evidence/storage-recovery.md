# Matriz de recuperação de armazenamento

Código testado: c70e2d95b98c05f46878431ab85bb1dc4817a9c4e91ad0e1aa2a97671cb2f359. Data: 2026-12-13.
Ambiente: rdk-kernel em QEMU RV64 virt, 256 MiB, disco raw descartável 4 MiB.
Hash, comandos, versão do QEMU e UART: [storage-recovery](storage-recovery/).

Reprodução: `RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh` e
`python3 scripts/test-storage-recovery.py --output-dir /tmp/recovery-proof`.
Restaurar imagem comum com `./build.sh`. Imagem de teste exige assinatura
RDK-BLOCK-TEST-v1 antes de escrever; o script provisiona/remove o disco.

| Falha / requisito | Prova observada |
|---|---|
| Handle removido na fila | Resposta negada, contador DMA sem incremento |
| Handle removido durante DMA | Resposta de um byte negada, sem dados |
| Cliente encerrado na fila | Pedido cancelado, sem DMA, endpoint recolhido |
| Cliente encerrado em voo | DMA termina antes de reutilizar slot; endpoint recolhido |
| Conclusão com ID inválido | Rejeição e reset, leitura posterior funcional |
| Timeout de escrita | Status incerto 8, apenas uma submissão, sem replay |
| Montagem depois da falha | Commit recusado, status 7 |
| Timeout de flush | Status incerto 8, apenas uma submissão |
| Três resets permitidos | Serviço continua online após terceiro reset |
| Próxima falha | Offline terminal; novas requisições sem DMA |
| Outro cliente aguardando | Recebe indisponibilidade, sem ficar bloqueado |
| Reset recusado | Offline, sem nova submissão/reutilização DMA |
| Recuperação no harness | Reset confirmado restaura leitura |
| Disco após teste | Guarda e setor vizinho preservados; setor 2 contém padrão de escrita incerta |

O harness usa IPC, handles, processos, serviço e driver reais durante o boot,
chamando poll manualmente. Injeção de timeout retém a observação de conclusão;
a escrita pode ocorrer no disco, como confirmado pelo host. Reset recusado é
simulado antes de tocar na arena DMA. O harness restaura o orçamento entre
cenários independentes; a política de produção não faz essa restauração.
Revogação significa remover o handle real da tabela neste teste; o fluxo
userspace de delegação/revogação é coberto pelas regressões existentes.

Regressões passaram: 9 testes Rust, boot normal e suíte assíncrona com dois
clientes U-mode, 40 leituras, escrita/flush e persistência entre guests.
A suíte de falhas entra na CI e seus artefatos são preservados.

Limites: QEMU RV64 único hart; sem validação de hardware físico, perda de
energia física, dispositivo hostil, hotplug, SMP ou IRQ VirtIO. Saúde/reset
administrativo por IPC continuam no backlog. A conclusão é a cobertura desta
matriz; não uma alegação de equivalência geral a sistemas profissionais.
CI aprovada para `d264de1`: [run 49148888958](https://github.com/rsdenck/rdk-os/actions/runs/49148888958), com Rust, boot/rede/armazenamento e Aurora host. M006 permanece aberto.
