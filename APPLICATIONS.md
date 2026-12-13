# Catálogo de aplicações e serviços do RDK OS

Este catálogo incorpora a direção de produto fornecida pelo usuário. Os nomes
são contratos de arquitetura e backlog, não uma declaração de aplicações
nativas já entregues. M006 ainda está em andamento. Protótipos no host não
concluem aplicações no guest. Cada item exige os critérios da seção 5 do
[roadmap](ROADMAP.md), incluindo PoC funcional e evidências preservadas.

As referências open source indicam inspiração funcional e de experiência.
Reuso de código exige decisão explícita, compatibilidade técnica, atribuição
e análise da licença de cada componente. A inspiração não implica port pronto
ou compatibilidade binária Linux. A linguagem principal dos serviços é Rust;
a interface Aurora segue QML/Qt Quick e o padrão gráfico oficial.

## 1. Aplicações essenciais do Aurora Desktop

| Aplicação ou componente | Nome técnico | Inspiração open source |
|---|---|---|
| Gerenciador de arquivos | `rdk-files` | Dolphin, Nautilus |
| Terminal | `rdk-terminal` | Alacritty, WezTerm |
| Configurações | `rdk-settings` | KDE System Settings |
| Monitor de recursos | `rdk-monitor` | Mission Center, btop |
| Calculadora | `rdk-calculator` | Qalculate! |
| Relógio | `rdk-clock` | GNOME Clocks |
| Calendário | `rdk-calendar` | GNOME Calendar |
| Captura de tela | `rdk-capture` | Flameshot |
| Área de transferência | `rdk-clipboard` | CopyQ |
| Motor de busca e pesquisa universal | `rdk-search` | KRunner, Albert (interface de busca) |
| Notificações | `rdk-notify` | Dunst |
| Loja de aplicativos | `rdk-store` | KDE Discover |

## 2. RDK Office

| Aplicação ou componente | Nome técnico | Inspiração open source |
|---|---|---|
| Editor de documentos | `rdk-writer` | LibreOffice Writer |
| Planilhas | `rdk-sheets` | LibreOffice Calc, IronCalc |
| Apresentações | `rdk-slides` | LibreOffice Impress |
| Leitor de PDF | `rdk-pdf` | Okular, MuPDF |
| Anotações | `rdk-notes` | Joplin, Logseq |
| Diagramas | `rdk-draw` | Draw.io |
| Organização de tarefas | `rdk-tasks` | Vikunja |
| Editor Markdown | `rdk-markdown` | MarkText |

## 3. Internet e comunicação

| Aplicação ou componente | Nome técnico | Inspiração open source |
|---|---|---|
| Navegador | `rdk-browser` | Servo, Chromium |
| Correio eletrônico | `rdk-mail` | Thunderbird |
| Mensagens | `rdk-chat` | Element, Matrix |
| Videoconferência | `rdk-meet` | Jitsi |
| Downloads | `rdk-downloads` | aria2 |
| Acesso remoto | `rdk-remote` | RustDesk, Remmina |
| Leitor RSS | `rdk-feed` | RSS Guard |
| Sincronização | `rdk-sync` | Syncthing |

## 4. Multimídia e criatividade

| Aplicação ou componente | Nome técnico | Inspiração open source |
|---|---|---|
| Reprodução multimídia | `rdk-player` | VLC, mpv |
| Música | `rdk-music` | Strawberry |
| Galeria | `rdk-photos` | Gwenview |
| Editor de imagens | `rdk-image` | GIMP, Krita |
| Editor de vídeo | `rdk-video` | Kdenlive |
| Editor de áudio | `rdk-audio` | Audacity |
| Câmera | `rdk-camera` | Kamoso |
| Gravador de tela | `rdk-recorder` | OBS Studio |
| Desenho vetorial | `rdk-vector` | Inkscape |

## 5. Infraestrutura e desenvolvimento

| Aplicação ou componente | Nome técnico | Inspiração open source |
|---|---|---|
| Editor de código | `rdk-code` | Zed, Lapce |
| Cliente Git | `rdk-git` | Gitui, Git Cola |
| Cliente SSH | `rdk-ssh` | OpenSSH |
| Cliente RDP/VNC | `rdk-connect` | Remmina |
| Banco de dados | `rdk-database` | DBeaver |
| Cliente de APIs | `rdk-api` | Bruno |
| Virtualização | `rdk-vm` | QEMU, virt-manager |
| Containers | `rdk-containers` | Podman |
| Kubernetes | `rdk-kube` | Headlamp |
| Logs | `rdk-logs` | lnav |
| Diagnóstico de rede | `rdk-network` | Wireshark |
| Infraestrutura remota | `rdk-infra` | Cockpit |

## 6. Segurança e privacidade

| Aplicação ou componente | Nome técnico | Responsabilidade |
|---|---|---|
| Cofre de senhas | `rdk-vault` | Credenciais e segredos |
| Autenticador | `rdk-auth` | MFA, TOTP e passkeys |
| Firewall | `rdk-firewall` | Políticas de rede |
| VPN | `rdk-vpn` | Conexões privadas |
| Segurança | `rdk-security` | Central de proteção |
| Permissões | `rdk-permissions` | Controle de capabilities |
| Backup | `rdk-backup` | Cópias e restauração |
| Criptografia | `rdk-crypto` | Operações criptográficas |
| Auditoria | `rdk-audit` | Histórico de operações |
| Privacidade | `rdk-privacy` | Controle dos dados pessoais |

## 7. Aplicações e componentes de IA

| Aplicação ou componente | Nome técnico | Responsabilidade |
|---|---|---|
| Assistente central | `rdk-mous` | Interface inteligente do sistema |
| Memória | `rdk-memory` | Memória contextual em /mem/ |
| Visão computacional | `rdk-vision` | Interpretação visual autorizada |
| Voz | `rdk-voice` | Reconhecimento e síntese |
| Automação | `rdk-automation` | Execução de rotinas |
| Agentes | `rdk-agents` | Agentes especializados |
| Modelos | `rdk-models` | Gerenciamento de modelos locais |
| Conhecimento | `rdk-knowledge` | Indexação de documentos |
| Tradução | `rdk-translate` | Tradução em tempo real |
| Fluxos de trabalho | `rdk-workflows` | Orquestração de tarefas |
| Contexto | `rdk-context` | Estado atual da interação |
| Políticas de IA | `rdk-ai-policy` | Autorizações e consentimento |

## 8. Bibliotecas próprias

| Biblioteca | Responsabilidade |
|---|---|
| `rdk-ui` | Componentes gráficos QML |
| `rdk-glass` | Transparência, reflexos e desfoque |
| `rdk-icons` | Iconografia oficial |
| `rdk-theme` | Cores e temas |
| `rdk-motion` | Animações |
| `rdk-window` | Integração de janelas e superfícies |
| `rdk-ipc` | Comunicação entre processos |
| `rdk-events` | Eventos do sistema |
| `rdk-fs` | Acesso ao sistema de arquivos |
| `rdk-net` | Comunicação de rede |
| `rdk-media` | Áudio e vídeo |
| `rdk-ai` | Integração com IA |
| `rdk-actions` | Ações tipadas executáveis pelo MOUS |
| `rdk-sdk` | Kit de desenvolvimento |

Bibliotecas são APIs consumidas pelas aplicações. Sua presença não exige um
processo independente por biblioteca. Serviços isolados são definidos por
responsabilidade, autoridade e recuperação de falhas; aplicações recebem
handles para serviços autorizados, nunca acesso implícito ao kernel ou DMA.

## 9. Separação do navegador

| Componente | Responsabilidade e fronteira |
|---|---|
| `rdk-browser` | Interface, abas, navegação, sessão, downloads e permissões do usuário. |
| `rdk-web-engine` | Renderização e execução de conteúdo web não confiável em processos isolados, com memória e acesso a recursos limitados. |
| `rdk-web-search` | Fachada/API web do motor rdk-search para MOUS e aplicações. Pode operar sem janela do navegador. |

`rdk-web-search` pesquisa e devolve resultados estruturados com URL, título,
origem e data. `rdk-browser` abre o resultado apenas quando solicitado ou
exigido pela tarefa. O mecanismo web não é a autoridade para executar ações
no sistema. Cookies, credenciais e sessões de navegação são separados por
perfil; o MOUS não recebe acesso irrestrito a eles.

### 9.1 Subsistema RDK Search

O motor usa seis componentes internos adicionais: `rdk-crawler`, `rdk-index`,
`rdk-rank`, `rdk-semantic`, `rdk-dns` e `rdk-research`. Eles são backlog de
infraestrutura, não seis aplicativos gráficos já entregues. DNS resolve
nomes; pesquisa recupera conteúdo de fontes e índices. O MOUS coordena o
escopo autorizado e a síntese conforme [RDK_SEARCH.md](RDK_SEARCH.md).

## 10. Nomes e fronteiras de serviço

- `rdk-audio` identifica o editor de áudio neste catálogo. Driver, serviço de
  reprodução/captura e API são responsabilidades distintas: usar referências
  qualificadas `driver/audio`, `service/audio` e `rdk-media` na arquitetura,
  mesmo quando documentos antigos chamam toda a infraestrutura de rdk-audio.
- `rdk-remote` oferece uma experiência de acesso remoto; `rdk-connect` é o
  cliente de protocolos RDP/VNC. Compartilhar bibliotecas sem duplicar
  protocolos, credenciais ou política de autorização.
- `rdk-search` é o motor central, consumido pela busca universal do Nexus.
  `rdk-web-search` é sua fachada de consulta web; `rdk-knowledge` indexa
  documentos autorizados. Manter origem, escopo e permissão por resultado.
  A arquitetura detalhada está em [RDK_SEARCH.md](RDK_SEARCH.md).
- `rdk-memory` guarda memória contextual. O namespace lógico `/mem/` ainda
  depende de VFS, isolamento por usuário, quotas e persistência. Não é acesso
  à memória física do kernel. Retenção, inspeção, exportação e exclusão pelo
  usuário são requisitos; segredos ficam no cofre, fora da indexação geral.
- `rdk-ai-policy` é a política do produto; `rdk-ai-core::policy` é uma base de
  código existente no host. Não são dois mecanismos de autorização concorrentes.
- `rdk-notify` e `rdk-clipboard` incluem serviços de sessão; clientes gráficos
  usam suas APIs. Clipboard não deve ser exposto globalmente a qualquer agente.
- `rdk-crypto` não implementa primitivas criptográficas improvisadas. Exigir
  bibliotecas avaliadas, fonte de entropia, proteção de chaves e testes próprios
  de integração. Atualização assinada não equivale a TLS ou boot verificado.
- `rdk-containers` exige recursos e ABI do RDK ou isolamento em VM. Podman,
  namespaces Linux, cgroups e imagens OCI não são compatibilidade já entregue.
  `rdk-vm` também depende de suporte do kernel e da arquitetura à virtualização.

## 11. Contrato comum de integração

Cada ação deve declarar versão de API, identificador de pedido, aplicativo,
identidade do chamador, handles dos recursos e escopo autorizado. Respostas
informam progresso, resultado verificável, recurso produzido, erro estruturado,
possibilidade de cancelamento e condição de resultado incerto.

A autorização permanece no serviço responsável. Tool Broker e confirmação da
interface complementam a verificação de capabilities no destino. Ações com
efeito externo, administrativo ou substituição destrutiva exigem confirmação
específica para ação e alvo. Conteúdo de documentos, páginas, mensagens e
respostas de IA entra como dado, sem poder autorizar ações.

Jobs longos devem ser assíncronos, com quotas, deadline, cancelamento definido
e recuperação. Repetir apenas operações explicitamente idempotentes; para
envio de e-mail, upload e sincronização, consultar o resultado ou a chave de
idempotência antes de reenviar uma operação de resultado desconhecido.

## 12. Fluxo de aceite: planilha, gráfico e PDF

Comando: “MOUS, crie uma planilha com meus gastos mensais, organize por
categoria, gere um gráfico e exporte em PDF.”

1. `rdk-mous` e `rdk-context` resolvem período, moeda, fonte dos gastos e
   destino. Dados ausentes devem ser solicitados; não fabricar valores.
2. `rdk-ai-policy` e `rdk-permissions` verificam acesso aos arquivos escolhidos.
   O usuário decide se algum dado pode sair do dispositivo.
3. `rdk-workflows` registra o job e resolve ações tipadas via `rdk-actions`.
   `rdk-files` fornece handles limitados aos documentos e ao destino.
4. `rdk-sheets` cria a planilha, calcula totais por categoria, aplica formatos
   e gera o gráfico. O usuário pode acompanhar a janela e as etapas do MOUS.
5. O serviço de exportação do Office gera o PDF. `rdk-pdf` abre e valida sua
   leitura; um leitor PDF não deve ser presumido como motor de conversão.
6. `rdk-files` conclui a gravação com integridade e tratamento de conflito.
   Substituição de arquivo existente exige política e confirmação específicas.
7. `rdk-notify` comunica a conclusão real, com links para planilha e PDF.
   O MOUS informa caminhos, abas/intervalos e resumo dos resultados.
8. O aceite confere os cálculos contra os dados de entrada, o gráfico, a
   abertura dos dois arquivos e a persistência depois de reiniciar a sessão.
   Testar permissão negada, disco cheio, cancelamento e falha durante exportação.

Esse fluxo é requisito de integração futura. Sua conclusão exige aplicações
reais no guest; o comando de exemplo e o desenho abaixo não são evidências.

```mermaid
sequenceDiagram
    actor U as Usuário
    participant M as rdk-mous
    participant P as Política e permissões
    participant W as rdk-workflows
    participant F as rdk-files
    participant S as rdk-sheets
    participant E as Exportação Office
    participant D as rdk-pdf
    participant N as rdk-notify
    U->>M: Criar gastos por categoria, gráfico e PDF
    M->>U: Resolver dados de origem e destino
    U-->>M: Fornecer dados e escopo
    M->>P: Validar ação, recursos e consentimento
    P-->>M: Capabilities limitadas ou recusa
    M->>W: Criar job autorizado
    W->>F: Abrir origem e reservar destino
    F-->>W: Handles de recursos
    W->>S: Criar planilha, categorias e gráfico
    S-->>W: Documento e resultado dos cálculos
    W->>E: Exportar o documento para PDF
    E-->>W: PDF e estado de exportação
    W->>D: Abrir PDF e confirmar leitura
    D-->>W: Resultado observado
    W->>F: Confirmar gravação e integridade
    F-->>W: Arquivos persistidos
    W->>N: Notificar conclusão e caminhos
    W-->>M: Resultado rastreável do job
    M-->>U: Mostrar e explicar o resultado
```

## 13. Dependências e ordem de entrega

| Frente | Pré-requisitos | Aceite mínimo |
|---|---|---|
| SDK e serviços básicos | M006, loader, memória, IPC, VFS, tempo e identidades. | Aplicação independente no guest acessa somente recursos concedidos e recupera falhas. |
| Essenciais da sessão | Compositor, entrada, persistência e serviços de sessão. | Abrir, usar, salvar, fechar e reabrir, com teclado e acessibilidade. |
| Loja e distribuição | Rede, pacotes assinados, instalação e recuperação. | Instalar, atualizar, remover e reverter pacote em disco real de teste. |
| Office e fluxo MOUS | Formatos, cálculo, gráficos, exportação e contratos de ações. | Fluxo da seção 12 completo, com dados conferidos e falhas tratadas. |
| Internet e comunicação | Sockets userspace, DNS, TLS, credenciais e codecs quando aplicáveis. | Resultado observado no serviço remoto de teste, sem duplicar efeitos incertos. |
| Multimídia e captura | Áudio, vídeo, codecs, GPU/câmera e permissões de sessão. | Capturar, reproduzir, editar e persistir conteúdo conforme a aplicação. |
| Desenvolvimento e infraestrutura | Processos, SDK, protocolos e isolamento/virtualização. | Operação real em ambiente de teste autorizado, com diagnóstico e recuperação. |
| Segurança e IA avançada | Entropia, cofre, auditoria, privacidade e recursos computacionais. | Autorizações negadas/permitidas, dados protegidos, revogação, retenção e quotas comprovadas. |

Todas as aplicações seguem Obsidiana e Alvorada com acento laranja, conforme
[graf/SISTEMA_GRAFICO.md](graf/SISTEMA_GRAFICO.md). Usar cores e componentes do
SDK, respeitar movimento reduzido e nunca substituir o ícone oficial.

## 14. Estado comprovado e evidências exigidas

- O repositório tem módulos de kernel para IPC, rede e armazenamento com PoCs
  RV64; isso não significa que os SDKs rdk-ipc/rdk-net/rdk-fs estejam entregues.
- Existem protótipos Aurora/MOUS e contratos de IA no host. Painéis de arquivos,
  terminal, notas e planilha nesses protótipos não concluem as aplicações do
  catálogo nem demonstram isolamento como processos nativos independentes.
- Não marcar as aplicações desta lista como instaláveis apenas por adicionar
  manifesto, ícone, tela, nome técnico, stub ou resposta simulada.
- Cada entrega deve registrar commit completo, ambiente, comandos, resultado
  observado, logs e limitações em docs/evidence/, usando o modelo do projeto.
- Cobrir fluxo normal, acesso negado, revogação, entradas inválidas, limites de
  recursos, cancelamento e recuperação. Em aplicativos de dados, conferir
  conteúdo e persistência. Em comunicação, observar o destino real de teste.

## 15. Sistema de arquivos RDKFS

O sistema de arquivos próprio será [RDKFS](RDKFS.md), em Rust. rdk-fs oferece
a API cliente, VFS resolve namespaces e rdkfs-service aplica autorização e
transações sobre armazenamento IPC. Indexação/memória usam eventos e dados
derivados, sem acesso implícito ao volume bruto. A biblioteca rdkfs iniciou
o codec; isso não conclui aplicações, persistência de arquivos ou instalação.

## 16. Plano de controle MOUS

rdk-mous assume o papel de IA controladora nativa, conforme
MOUS_CONTROL_PLANE.md. O provedor escolhido recebe contexto técnico e participa
da gestão do sistema; o runtime local mantém autoridade, jobs e execução.
Essa direção substitui qualquer descrição anterior do MOUS apenas como cliente
autorizado. Aplicações e RDKFS publicam operações e estado para a sessão de
controle. Conexão, inventário e execução no guest continuam pendentes de PoC.

## 17. Comunicação nativa entre servidores

RDK PROTO integra a infraestrutura do RDK OS conforme RDK_PROTO.md, sem ser
mais um aplicativo gráfico. Pode apoiar comunicação e gestão entre nós, mas
replicação, sincronização e ações remotas exigem contratos próprios e
autorização no destino. Não substituir protocolos de provedores externos
por RDK PROTO nem presumir port Rust a partir da referência Go.
