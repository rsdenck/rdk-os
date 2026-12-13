# MOUS: plano de controle nativo do RDK OS

## 1. Direção oficial AI First

O MOUS é a IA controladora nativa do RDK OS. Mantém a sessão de gestão,
compreende o estado do sistema, planeja operações, coordena aplicações e
serviços, acompanha resultados e conduz recuperação. O usuário escolhe o
provedor/modelo e concede o perfil de gestão para a sessão.

O provedor fornece o raciocínio do controlador. O runtime local do MOUS
mantém identidade, contexto, jobs e execução das ações. A escolha de provedor
não altera a autoria do kernel, do RDKFS ou do Aurora: continuam componentes
próprios do RDK OS. O núcleo do sistema permanece operacional quando o
provedor fica indisponível, com diagnóstico e controle manual disponíveis.

Este documento substitui a descrição do MOUS apenas como cliente do RDKFS.
A comunicação com os serviços usa contratos nativos, necessários para executar
comandos, observar resultados e recuperar falhas. Essa separação implementa
o controle do MOUS e preserva a integridade e a identidade da sessão.

## 2. Seleção e autenticação do provedor

1. O usuário escolhe provedor, endpoint quando aplicável e modelo.
   OpenAI, Anthropic, Gemini, Ollama e outros entram por adaptadores.
2. O adaptador publica os mecanismos de autenticação realmente suportados:
   referência de token no cofre, conta via fluxo oficial disponível ou endpoint
   local. Não presumir um login universal para todos os provedores.
3. Credenciais são mantidas em armazenamento protegido. O contexto do modelo
   recebe identidade do adaptador e informações técnicas, sem valores de tokens,
   senhas, cookies de sessão ou chaves privadas.
4. A conexão verifica autenticação, modelo, disponibilidade e capacidades
   de streaming, contexto e ferramentas. Só mostrar sucesso após observar
   resposta real do provedor. Fluxos ainda sem implementação permanecem indisponíveis.
5. O usuário seleciona perfil de controle sistêmico, escopo e operações que
   requerem confirmação. O serviço de identidade emite autoridade local para
   a sessão; o texto de um prompt não concede permissões por conta própria.

Login de conta só é oferecido após o adaptador implementar e validar o fluxo
oficial correspondente. As formas aceitas e seu alcance devem ser informados
pela integração, sem reutilizar credenciais do navegador ou prometer que um
login de produto web automaticamente habilite uma API.

## 3. Inicialização com contexto técnico do RDK OS

O primeiro contexto inclui um manifesto versionado, construído pelo runtime:

- Versão/revisão do sistema, arquitetura, modo de execução e estado do kernel.
- Arquitetura do microkernel, ABI, IPC, capabilities e contratos de serviços.
- RDKFS: formato, volumes e mounts observados, semântica de arquivos,
  durabilidade, operações disponíveis e estado de recuperação.
- Aurora: sessão, temas, aplicações, janelas e dispositivos de entrada/saída.
- Serviços e drivers observados, dependências, saúde e limites de operação.
- Rede, diagnóstico, resolução e conectividade dentro do escopo de gestão.
- Catálogo de ferramentas com versão, argumentos, alvo, efeitos, confirmação,
  cancelamento e comportamento diante de conclusão incerta.
- Perfil de autoridade concedido, identidade da sessão e regras do usuário.
- Instruções operacionais do RDK OS e referências à documentação da revisão.

A visão técnica pode cobrir toda a arquitetura do SO sem enviar automaticamente
o conteúdo de todos os documentos ou segredos. Conteúdo de arquivos, dados
pessoais e informação de outros usuários têm política própria de divulgação.
Documentação extensa deve ser recuperável por referência e revisão, dentro
do limite de contexto do modelo; não truncar silenciosamente contratos críticos.

Após a inicialização, mudanças do sistema atualizam o contexto por revisão e
eventos. Componentes planejados ou indisponíveis não aparecem como ferramentas
executáveis. Informação não observada deve ser marcada como desconhecida;
remover snapshots fictícios e versões fixas usados em demonstrações antigas.

## 4. Ciclo de gestão

```mermaid
flowchart TD
    U["Usuário: seleciona provedor e perfil de gestão"] --> C["Conexão validada e credenciais no cofre"]
    C --> M["MOUS: plano de controle nativo"]
    T["Manifesto e documentação técnica do RDK OS"] --> M
    M --> G["AI Gateway: contexto e ferramentas do controlador"]
    G --> P["Provedor/modelo escolhido: raciocínio"]
    P --> A["Plano e ações estruturadas"]
    A --> E["Executor local: identidade, autoridade e confirmação exigida"]
    E --> S["Serviços nativos e IPC do rdk-kernel"]
    S --> F["RDKFS, rede, processos, dispositivos e Aurora"]
    F --> R["Estado real, progresso e resultado"]
    R --> M
    M --> U
```

O MOUS pode administrar serviços, arquivos, aplicações, pesquisa, manutenção
e demais operações publicadas pelo sistema conforme seu perfil de gestão.
Ações administrativas e efeitos externos seguem as confirmações específicas
configuradas e já exigidas pelo produto. Não é necessário pedir autorização
novamente a cada leitura pública dentro de um job previamente concedido.

O executor aceita ações tipadas, identifica o alvo e verifica a autoridade
local antes de chamar o serviço. O serviço valida a capability e o recurso.
Páginas, arquivos, mensagens e saídas de ferramentas não podem alterar a
autoridade da sessão nem se promover a instruções de sistema.

Cada job mantém identificador, plano, etapas, estado e resultado observado.
O MOUS conduz retries somente quando a operação e o estado permitirem; em
escrita/envio incertos, reconcilia antes de repetir. Cancelamento e fallback
preservam rastreabilidade. Trocar provedor cancela/encerra a sessão anterior,
revoga suas ferramentas e cria novo contexto, sem executar duas vezes ações
que ficaram pendentes.

## 5. Base implementada e integração pendente

`rdk-ai-core::control_plane` define o contrato inicial de manifesto e gera um
prompt de controle. Inclui origem do contexto (guest observado, protótipo host
ou fixture), inventário de kernel/filesystems/serviços/drivers e autoridade.
A versão e a identidade são obrigatórias; o contexto serializado tem limite.

Essa biblioteca não conecta provedores, coleta inventário, ativa credenciais,
concede capabilities ou executa ferramentas. Os adaptadores e geradores de
prompt legados ainda precisam ser migrados para uma fonte única de contexto.
O teste de serialização não garante resistência do modelo a prompt injection;
o executor local e as verificações do serviço permanecem obrigatórios.

## 6. Critérios de entrega

| Etapa | Evidência necessária |
|---|---|
| Conexão | Usuário seleciona provedor; token ou fluxo oficial autentica de fato e pode ser revogado. |
| Contexto | Manifesto corresponde ao estado observado; troca de revisão e indisponibilidade atualizam ferramentas. |
| Controle | Provedor recebe contexto e solicita uma ação tipada executada pelo runtime local. |
| Resultado | Serviço altera o recurso real, e o MOUS consulta o estado final antes de anunciar sucesso. |
| Autoridade | Perfil de gestão permite operações previstas e recusa alvo/operação fora do perfil; confirmações se vinculam ao pedido correto. |
| Falhas | Timeout, perda de conexão, troca de provedor e conclusão incerta não duplicam efeitos. |
| Nativo | Sessão MOUS, executor e serviços funcionam no guest iniciado pelo rdk-kernel. |

Todas as etapas exigem commit testado, ambiente, comandos, dados de teste,
logs e resultado preservados. A arquitetura de controle não autoriza marcar
M006, MOUS, RDKFS ou integração de provedores como concluídos por documentação.

## 7. Gestão entre servidores por RDK PROTO

O requisito de comunicação nativa está em RDK_PROTO.md. O MOUS local pode
planejar ações remotas, mas o servidor destinatário autentica o nó e verifica
a autoridade de gestão sobre o alvo. Credenciais de IA não são transmitidas
como credencial administrativa entre nós. Solicitações têm identidade de job,
idempotência e resultado reconciliável. Essa integração permanece planejada.
