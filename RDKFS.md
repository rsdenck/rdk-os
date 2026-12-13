# RDKFS: RDK File System

RDKFS é o sistema de arquivos próprio planejado para o RDK OS, desenvolvido
em Rust e projetado para isolamento por serviços, integração autorizada com
IA e armazenamento moderno. O kernel permanece responsável por proteção,
capabilities, IPC, memória e dispositivos; a lógica do sistema de arquivos
deve evoluir para um serviço userspace supervisionado.

Estado: a biblioteca `rdkfs` contém somente o codec de superbloco experimental
`no_std`. Não há formatador, montagem, árvore de diretórios, alocador de blocos,
VFS, arquivos persistentes nem integração do RDKFS ao guest ainda. A prova de
persistência VirtIO Block existente valida setores, não arquivos RDKFS.

## 1. Fronteiras de arquitetura

```mermaid
flowchart TD
    M["MOUS: plano de controle nativo"] -.-> E["Executor de gestão e autoridade da sessão"]
    E -.-> SDK["rdk-fs: API de operações"]
    A["Aplicações Aurora"] -.-> SDK
    SDK -.-> V["Serviço VFS: nomes, mounts e handles"]
    V -.-> F["rdkfs-service: arquivos e transações"]
    F -.-> LIB["rdkfs: formatos e algoritmos Rust"]
    F -.-> IPC["IPC e capabilities do rdk-kernel"]
    IPC --> B["Serviço de armazenamento assíncrono atual"]
    B --> D["VirtIO Block: DMA, setores e flush"]
    F -.-> E["Eventos de alteração autorizados"]
    E -.-> I["Indexação e memória contextual"]
```

Linhas pontilhadas representam integrações de destino. O codec existente
não demonstra que o serviço ou as relações planejadas estejam entregues.
VFS e RDKFS são responsabilidades distintas. `rdk-fs` é a biblioteca cliente;
`rdkfs` define formato/algoritmos sem APIs do host; `rdkfs-service` será a
fronteira de processo, autoridade e recuperação. O serviço recebe capability
limitada ao volume, sem ponteiros DMA ou acesso físico irrestrito.

## 2. Objetivos de armazenamento

- Metadados versionados, checksums e validação de limites antes de alocação.
- Formato little endian independente de RV64, x86-64 ou AArch64; testes de
  portabilidade precedem alegações de suporte de plataforma.
- Blocos lógicos de 4096 bytes na versão experimental. O driver atual usa
  setores de 512 bytes; o adaptador de volume deve compor oito setores e
  validar offset, capacidade e alinhamento.
- Não assumir escrita atômica de 4096 bytes. Detectar e tratar writes parciais,
  falha entre setores, erro de flush e conclusão incerta no transporte.
- Protocolo transacional para metadados, com raízes redundantes e ordenação
  explícita de escrita/flush. Copy-on-write de metadados é direção proposta;
  seleção de raiz, coleta de blocos e recuperação exigem especificação e PoC.
- Quotas, contrapressão, limite de descritores/jobs, cache delimitado e erros
  estruturados. Cache volátil não comprova persistência.
- Operações assíncronas por IPC; efeito confirmado somente no nível de
  durabilidade contratado. Uma resposta de Stage ou Commit de setor não é
  uma transação de arquivos durável nem implica flush.
- Arquivos, diretórios, identidade de objetos, permissões e atributos devem
  receber semântica explícita antes de compatibilidade POSIX ser declarada.

Snapshots, reflinks, compressão, criptografia por volume/arquivo, checksums
de dados, TRIM e otimização NVMe são frentes futuras. Não são recursos já
implementados, nem podem preceder recuperação correta do núcleo mínimo.

## 3. Superbloco experimental v0

Implementação atual: `rdkfs/src/lib.rs`. Bloco fixo de 4096 bytes:

| Offset | Tamanho | Campo |
|---|---|---|
| 0 | 8 | Magic: RDKFS seguido de três bytes zero. |
| 8 | 4 | Versão experimental, atualmente 0. |
| 12 | 4 | Tamanho de bloco, atualmente 4096. |
| 16 | 8 | Quantidade total de blocos. |
| 24 | 8 | Bloco da raiz, sem implementação da raiz ainda. |
| 32 | 8 | Geração do superbloco. |
| 40 | 8 | Flags de features; atualmente devem ser zero. |
| 48 | 4 | CRC-32 IEEE do bloco com este campo zerado. |
| 52 | 4044 | Reservado, preenchido com zero. |

Todos os inteiros são little endian. A geometria exige no mínimo três blocos;
0 e 1 são reservados para futuras cópias de metadados, e a raiz deve estar no
intervalo de 2 até total_blocks menos 1. Multiplicação de tamanho deve ser
verificada contra overflow e capacidade real informada pelo adaptador.

O parser rejeita bloco incompleto, magic, versão, tamanho, flags, campos
reservados, checksum e geometria inválidos. Flags desconhecidas não são
silenciosamente aceitas. CRC detecta corrupção acidental e não autentica
conteúdo malicioso; acesso autorizado e eventual criptografia são camadas
separadas. O formato v0 não é estável nem apropriado a dados de produção.

Não existe ainda escolha automática entre cópias de superbloco. Maior geração
com CRC válido, isoladamente, não comprova que toda a árvore referenciada foi
persistida. A recuperação precisa validar a transação e os objetos alcançados.

## 4. MOUS como plano de controle nativo

O MOUS é a IA controladora do RDK OS, conforme
[MOUS_CONTROL_PLANE.md](MOUS_CONTROL_PLANE.md). Seu perfil de gestão permite
coordenar arquivos, volumes, indexação e recuperação pelos contratos nativos.
O provedor recebe o contexto técnico do RDKFS e devolve planos e ações ao
executor local. O conteúdo dos arquivos continua independente da disponibilidade de modelos.
Criar, abrir, salvar e recuperar arquivos não deve depender de inferência.

- Indexação usa eventos versionados de criação, mudança e exclusão com
  identidade/revisão do objeto. Consumidores precisam de handle autorizado.
- Embeddings e índices são derivados reconstruíveis; ficam fora do caminho
  crítico de commit e não podem comprometer a integridade do volume.
- Proveniência, etiquetas e contexto podem usar metadados em namespaces
  definidos, com limites. Não embutir credenciais ou estado privado de agentes
  em atributos públicos de arquivos.
- `rdk-memory` usa `/mem/` como namespace lógico com quotas, retenção,
  inspeção e exclusão pelo usuário. O mount e a política ainda não existem;
  não confundir esse caminho com memória física do kernel.
- `rdk-search` e `rdk-knowledge` devem respeitar revogação, exclusão e separação
  por usuário. Nenhum resultado deve vazar trechos ou nomes de arquivos
  proibidos, inclusive por índices ou caches antigos.
- Conteúdo de arquivo é dado sem autoridade para conceder permissões ou
  instruir operações do MOUS. Inferência remota exige política de dados.

## 5. Recuperação e testes obrigatórios

| Etapa | Entrega | Evidência para fechar |
|---|---|---|
| Formato mínimo | Codec seguro de superbloco e testes de corrupção. | Roundtrip, limites, checksums, versões/features rejeitadas e compilação no_std. Implementação inicial presente. |
| Adaptador de volume | Blocos RDKFS sobre serviço IPC de setores. | Leitura/escrita de bloco completo, limites de volume, erro parcial e flush no guest. |
| Metadados e alocação | Objetos, diretórios, extents/mapas e referências. | Sem sobreposição, dupla alocação ou referências fora do disco; disco cheio tratado. |
| Transações | Ordenação de persistência e recuperação de raiz. | Cortar execução após cada escrita/flush; reabrir somente estado comprometido válido. |
| Ferramentas | mkfs, verificador e recuperação offline. | Disco descartável, recusa de alvo errado, relatório de dano e reparo explícito. |
| VFS e serviço | Mount, handles, operações e supervisão. | Processo U-mode cria/salva/reabre arquivo com autorização e negação demonstradas. |
| IA e indexação | Eventos, revisão, quotas e isolamento. | Indexação assíncrona, exclusão/revogação sem vazamento e reconstrução do índice. |
| Instalação | Root filesystem e boot do disco. | Instalar, reiniciar, atualizar, reverter e recuperar no guest e nas plataformas homologadas. |

Fuzzing de estruturas em disco, imagens truncadas, arquivos grandes,
concorrência, falha do serviço, corrupção de cópias e perda de energia simulada
são requisitos. Um mount deve recusar volume inseguro ou abrir em modo
explicitamente limitado; nunca reparar ou formatar discos automaticamente.

## 6. Validação inicial

```bash
cargo test --locked -p rdkfs
cargo check --locked -p rdkfs --target riscv64gc-unknown-none-elf
```

Os testes iniciais verificam roundtrip e layout, vetor CRC conhecido, alteração
individual de cada um dos 4096 bytes, truncamento, overflow, capacidade e
semântica desconhecida mesmo com CRC recalculado. São testes de biblioteca;
não substituem a PoC de volume, montagem ou arquivo persistente no guest.
A biblioteca integra o workspace e será incluída no job Rust existente da CI.

## 7. Integração futura com servidores

RDK PROTO é o protocolo planejado entre servidores, conforme RDK_PROTO.md.
Replicação de arquivos ou metadados exige protocolo próprio de consistência,
versões, autorização e recuperação acima do transporte. A existência do
protocolo não torna o RDKFS distribuído nem fornece backend durável hoje.
