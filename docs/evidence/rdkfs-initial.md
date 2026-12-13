# RDKFS: codec inicial de superbloco

Código testado: 5e68fb62f8dc2b36549fe4b78f2ff94a7df671df6aebcee457e6285ecd87ad92. Data: 2026-12-13.
Ambiente de teste: host x86-64; compilação no_std para RV64 bare metal.
Compilador: rustc 1.97.1 (8bab26f4f 2026-07-14). Biblioteca sem dependências externas e sem unsafe.

Reprodução:

```bash
cargo test --locked -p rdkfs
cargo check --locked -p rdkfs --target riscv64gc-unknown-none-elf
```

| Critério | Observado |
|---|---|
| Codificar/decodificar | Roundtrip e layout little endian aprovados. |
| CRC | Vetor IEEE conhecido aprovado. |
| Corrupção | Inversão de um bit em cada um dos 4096 bytes recusada. |
| Limites | Truncamento, geometria, capacidade insuficiente e overflow recusados. |
| Evolução de formato | Versão, bloco, flags e reservado incompatíveis recusados mesmo com CRC recalculado. |
| Portabilidade inicial | Compilação no_std RV64 aprovada. |

Cinco testes aprovados. Logs: [testes](rdkfs-initial/tests.log) e
[compilação](rdkfs-initial/no-std-check.log).

PoC funcional desta entrega é somente o codec de biblioteca. Não é execução
de um sistema de arquivos no guest: não houve criação de volume, mount,
arquivos persistentes, recuperação transacional nem instalação. Formato v0
experimental. CRC não autentica dados. Matriz de evolução em [RDKFS.md](../../RDKFS.md).
A CI inclui os testes no workspace e a compilação bare metal; resultado remoto
pendente de confirmação. Nenhum marco de filesystem foi fechado.
