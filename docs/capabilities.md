# Capabilities IPC do RDK Kernel

O kernel mantém capabilities como handles por processo. Um handle identifica
um endpoint e um conjunto de direitos. Cada syscall IPC resolve o handle na
tabela do processo corrente e verifica o direito requerido antes de usar o
endpoint. A identidade do remetente vem do kernel.

## Direitos

| Direito | Uso atual |
|---|---|
| `Read` / `Write` | Direitos genéricos reservados para serviços de dados |
| `Send` | Enviar mensagem ao endpoint |
| `Receive` | Receber mensagem do endpoint |
| `Delegate` | Conceder direitos de dados limitados de um handle |
| `Revoke` | Invalidar concessões diretas derivadas do handle |

`SYSCALL_CAP_DELEGATE` (14) exige `Delegate` na origem, um processo alvo vivo,
um alvo diferente do concedente, direitos não nulos e um subconjunto dos
direitos da origem. A concessão aceita apenas `Read`, `Write`, `Send` e
`Receive`; bits desconhecidos e `Delegate`/`Revoke` não podem ser concedidos.
Assim, a implementação atual limita a cadeia a uma geração: handles derivados
não podem delegar nem revogar.

`SYSCALL_CAP_REVOKE` (15) exige `Revoke` na origem e remove todas as concessões
diretas emitidas por aquele handle. A segunda revogação retorna zero. Quando o
concedente termina, suas concessões são removidas. A remoção da última
capability de um endpoint órfão libera o slot do endpoint. IDs de handles não
voltam a ser usados durante a vida do processo; PIDs também são monotônicos.

## Prova automatizada

O init e o cliente executam em U-mode no QEMU RV64. O init tenta delegar sem
`Delegate` e ampliar `Send` para `Send|Write`; ambos os pedidos devem falhar.
Depois concede somente `Send`, envia o ID ao cliente por IPC, e o cliente usa
essa capability em outro endpoint. O init revoga a concessão e reenvia o ID
antigo; o próximo `send` do cliente deve ser recusado. `test-boot.sh` exige os
marcadores de uso, delegação, revogação, negação e a ordem causal entre eles.

## Limites atuais

- O kernel ainda é single-hart e as tabelas globais são serializadas pelo
  handler M-mode; não há locking para SMP.
- Revogação cobre somente concessões diretas, pois uma concessão não pode
  carregar `Delegate` ou `Revoke`.
- A política de quais aplicações recebem `Delegate`/`Revoke` ainda é definida
  por quem constrói os handles. Não existe serviço de policy/admin em userspace.
- Não há quotas por processo para endpoints, mensagens ou concessões.
- IPC usa polling cooperativo; bloqueio/wake e preempção por timer ainda não
  estão implementados.
