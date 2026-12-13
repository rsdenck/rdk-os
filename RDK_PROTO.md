# RDK PROTO: comunicação nativa entre servidores RDK OS

RDK PROTO é o protocolo próprio definido para comunicação entre servidores
RDK OS. Fonte de referência: [rsdenck/rdk-proto](https://github.com/rsdenck/rdk-proto).
A integração deverá funcionar como serviço nativo userspace, com transporte
pelo serviço de rede, persistência local e supervisão do RDK OS.

Esta definição não declara que o protocolo já esteja integrado ao guest,
que a referência seja uma implementação Rust ou que comunicação entre dois
servidores RDK OS já tenha sido homologada.

## 1. Referência examinada

Revisão: `3b78d7591f6086cddac4b7ac25c5545e19dc1ae6`, branch `master`.

| Item observado | Estado na referência |
|---|---|
| Nome interno | RS Protocol, com prefixos e formatos RS. O produto integrado será RDK PROTO. |
| Linguagem | Go; módulo `rsproto`, go.mod exige Go 1.24. |
| Transporte | Link sobre TCP com handshake efêmero, frames, rekey e filas limitadas. |
| Identidade e sessão | Pacotes próprios para identidade, prekeys, handshake e ratchet. |
| Mensagens | Mailbox/store-and-forward e semântica at-least-once descritas. |
| Outros módulos | Privacidade/onion, Merkle, ledger, SDK, store e monitor. |
| Arquivos, chamadas e aplicações | O README informa que estão especificados, com implementação pendente. |
| Integração RDK OS | Não demonstrada na referência consultada. |

Fontes fixadas na revisão:
[README](https://github.com/rsdenck/rdk-proto/blob/3b78d7591f6086cddac4b7ac25c5545e19dc1ae6/README.md),
[go.mod](https://github.com/rsdenck/rdk-proto/blob/3b78d7591f6086cddac4b7ac25c5545e19dc1ae6/go.mod),
[transporte](https://github.com/rsdenck/rdk-proto/blob/3b78d7591f6086cddac4b7ac25c5545e19dc1ae6/docs/transport.md)
e [notas de segurança](https://github.com/rsdenck/rdk-proto/blob/3b78d7591f6086cddac4b7ac25c5545e19dc1ae6/docs/security-notes.md).
Descrições de completude no repositório externo não substituem PoCs no RDK OS.

## 2. Posição na arquitetura

```mermaid
flowchart TD
    M["MOUS: controlador do servidor A"] -.-> E["Executor local e autoridade da sessão"]
    A["Serviços e aplicações do servidor A"] -.-> PA["RDK PROTO: serviço nativo A"]
    E -.-> PA
    PA -.-> IA["Identidade do nó, confiança e autorização"]
    PA -.-> NA["Serviço de rede A: sockets, DNS e limites"]
    NA -.-> KA["rdk-kernel A: IPC e dispositivos"]
    NA -.-> W["Transporte e sessão entre servidores"]
    W -.-> NB["Serviço de rede B"]
    NB -.-> PB["RDK PROTO: serviço nativo B"]
    PB -.-> IB["Identidade do par e autorização no destino"]
    IB -.-> B["Serviço destinatário do servidor B"]
    PA -.-> DA["Persistência local A: filas e estado"]
    PB -.-> DB["Persistência local B: deduplicação e resultados"]
    DA -.-> FA["RDKFS planejado"]
    DB -.-> FB["RDKFS planejado"]
```

As relações são de destino e ainda exigem integração. IPC/capabilities
controlam processos locais; RDK PROTO transporta comunicação entre nós.
TCP/IP continua sendo transporte subjacente. Não transformar frames recebidos
em syscalls irrestritas nem executar instruções remotas diretamente no kernel.

O porte Rust precisa manter compatibilidade de wire format com a referência
escolhida ou introduzir perfil/versionamento explicitamente distinto. Não
renomear magic, identidades, domínios de derivação ou algoritmos silenciosamente.
A referência Go pode servir de oráculo de interoperabilidade no host; runtime
Go no guest não está entregue nem pode ser presumido.

## 3. Identidade, confiança e autorização

Antes de qualquer operação de gestão, exigir autenticação mútua da identidade
do servidor e vínculo dessa identidade com chaves e política local. Descobrir
IP/porta ou concluir um handshake efêmero não basta para confiar em um nó.

A documentação do transporte informa que o link isolado não autentica a
identidade do peer. Portanto, o perfil servidor-servidor deve especificar e
testar a camada de autenticação acima do link, incluindo matrícula, rotação,
revogação, expiração e tratamento de mudança de chave.

A autoridade de um MOUS sobre o servidor A não concede automaticamente
controle sobre B. O destino decide operações, recursos e contexto aceitos.
Gestão remota precisa de identidade, alvo, job, escopo e resultado rastreável.
Tokens de provedores de IA e chaves privadas permanecem no cofre local.

## 4. Entrega, persistência e recuperação

Mensagens at-least-once podem ser reentregues. Para operações com efeitos,
usar identificador estável e deduplicação durável no destino; não prometer
exactly-once porque há ACK ou ledger. Repetir Send com novo identificador pode
criar uma nova operação. Após perda de conexão, consultar o estado do pedido
antes de repetir uma ação incerta.

Persistência deve definir quando enfileiramento, execução e ACK se tornam
duráveis, com ordenação de flush e recuperação após queda. RDKFS ainda está
em formato experimental; sua existência não fornece hoje esse backend.
Chaves, contadores/epochs e estado de sessão exigem consistência para evitar
reuso de nonce ou aceitar replay depois de restauração.

A referência documenta limitações de recuperação quando o estado da sessão é
perdido. O perfil RDK OS precisa implementar reconexão/re-handshake explícitos,
quarentena de estado corrompido, orçamento de tentativas, backoff, cancelamento,
quotas, deadlines e resultado terminal claro. Limitar frames, filas, peers,
recurso de CPU e consumo de armazenamento antes de aceitar cargas remotas.

Replicação de RDKFS, consenso de cluster, transferência de arquivos completos
e execução distribuída são protocolos de aplicação adicionais. Não atribuir
essas propriedades automaticamente ao transporte de mensagens existente.

## 5. Estado de segurança e governança

A referência declara primitivas criptográficas próprias e ausência de auditoria
independente. Não classificar o canal como seguro para produção nem como PQC
comprovado por existirem testes, ratchet, criptografia ou estruturas Merkle.
A adoção deve registrar modelo de ameaças, perfil de identidade, revisão
independente e resultados de interoperabilidade antes de dados reais.

O README externo contém uma regra histórica de não versionamento; o RDK OS
mantém seu requisito de commits, histórico e evidências. Fixar revisão/perfil
para cada teste e atualização. A licença de reuso deve ser definida antes de
copiar código; a raiz consultada não apresenta arquivo LICENSE. Nesta entrega,
a referência foi lida e testada isoladamente, sem importar código ou alterar
o repositório do protocolo.

## 6. Plano de integração e aceite

| Etapa | Entrega | Evidência exigida |
|---|---|---|
| Baseline da referência | Revisão fixada, ferramentas e resultados. | Logs de testes com Go 1.24; divergências documentadas, sem concluir segurança criptográfica. |
| Contrato de integração | Perfil RDK OS e formatos/versionamento. | Vetores e limites publicados; compatibilidade ou ruptura de perfil explícita. |
| Implementação Rust | Codec e estado de sessão isolados do host/kernel. | Testes diferenciais Go/Rust, corrupção, framing parcial e fuzzing. |
| Identidade de servidores | Matrícula, autenticação mútua e revogação. | Nó não confiável e chave revogada recusados; identidade não reduzida a IP. |
| Serviço nativo | Daemon supervisionado, rede e persistência. | Dois guests rdk-kernel trocam mensagem e reiniciam sem perda/duplicação indevida de efeito. |
| Recuperação | Queda, timeout, reentrega e estado corrompido. | Job tem resultado reconciliável; nenhuma retomada insegura de chaves/contadores. |
| Gestão MOUS | Operações remotas tipadas e consentimento por destino. | Ação permitida/negada, confirmação quando exigida e resultado real observado em B. |
| Homologação | Carga e auditoria por plataforma. | Capturas, logs, commit, perfil, dados de teste e limitações preservados. |

## 7. Resultado do baseline consultado

Em 2026-12-13, `go test ./...` com Go 1.24.0 terminou com erro de setup em
`rsstore_compact_test` e `rsstore_testdebug`: importam `rsproto/rsstore`, ausente
na revisão examinada. Pacotes crypto, identity, protocol, transport, SDK,
messaging e store reportaram sucesso; isso não aprova o comando global nem
segurança criptográfica. Evidência em docs/evidence/rdk-proto-reference.md.
A cópia de teste e os caches ficaram em /tmp, sem alterações no remoto.

Portas, descoberta, ALPN, perfil criptográfico e negociação entre versões não
são fixados por este documento sem conferir a especificação e testes do perfil.
A integração continua pendente até cumprir os critérios no guest.

Backlog rastreável: [issue #23](https://github.com/rsdenck/rdk-os/issues/23).
