# RDK Search e pesquisa autônoma do MOUS

Direção arquitetural do RDK OS. Este documento define componentes, contratos
e critérios de aceite; não declara que o motor, crawler ou DNS nativo já
estejam implementados. O kernel possui rede demonstrada em QEMU, mas a API
completa de sockets userspace, DNS, TLS e os serviços abaixo ainda precisam
ser desenvolvidos, integrados e validados conforme ROADMAP.md.

## 1. Componentes

| Componente | Nome técnico | Responsabilidade |
|---|---|---|
| Motor de busca | `rdk-search` | Coordenar consultas, fontes locais e web, filtros, cache e resultados. |
| Navegador | `rdk-browser` | Apresentar páginas e resultados quando o usuário desejar abrir uma janela. |
| Renderização web | `rdk-web-engine` | Renderizar conteúdo não confiável em processos isolados e com limites. |
| Coletor de páginas | `rdk-crawler` | Buscar URLs permitidas, extrair conteúdo e registrar metadados de origem. |
| Indexador | `rdk-index` | Construir índices lexicais, documentos e referências para recuperação. |
| Classificação | `rdk-rank` | Ordenar resultados por relevância, procedência, atualidade e diversidade. |
| Pesquisa semântica | `rdk-semantic` | Recuperação por significado, com modelos e índices versionados. |
| Resolução DNS | `rdk-dns` | Resolver nomes de domínio com cache, limites e política de transporte. |
| Inteligência de pesquisa | `rdk-research` | Planejar subconsultas, comparar evidências e produzir síntese rastreável. |
| Assistente | `rdk-mous` | Interpretar voz/comando, manter contexto, mostrar progresso e responder. |

`rdk-search` passa a ser o motor central de busca. A busca universal do Nexus
é um cliente desse motor, mantendo filtros locais e web. `rdk-web-search`,
já previsto no catálogo, passa a ser a fachada/API de consulta web sobre
`rdk-search`, sem criar um segundo motor concorrente. O índice de documentos
pessoais permanece separado do índice público e sujeito a capabilities.

## 2. DNS não é motor de pesquisa

Os endereços abaixo são as opções de resolvedores indicadas no requisito:

| Endereço IPv4 | Provedor | Função |
|---|---|---|
| `1.1.1.1` | Cloudflare | Resolução DNS. |
| `8.8.8.8` | Google | Resolução DNS. |
| `9.9.9.9` | Quad9 | Resolução DNS. |
| `208.67.222.222` | OpenDNS | Resolução DNS. |
| `94.140.14.14` | AdGuard | Resolução DNS. |

DNS traduz nomes em registros, como endereços de servidores. Ele não busca
biografias, artigos, repositórios ou trabalhos sobre Linux. Essas informações
vêm de índices, páginas e APIs de pesquisa. Ter cinco resolvedores não fornece
cinco índices web nem comprova cinco fontes independentes de conteúdo.

A configuração deve definir um resolvedor preferido e alternativas, com
fallback por falha, latência e política. Não transmitir toda consulta para
todos os provedores automaticamente. Respeitar TTL, limites, cache negativo,
respostas truncadas e timeouts; distinguir nome inexistente de indisponibilidade.
DoH/DoT dependem de TLS, validação de certificados e configuração de endpoint;
não podem ser presumidos apenas porque o IPv4 está configurado. DNSSEC e TLS
protegem propriedades diferentes e precisam de critérios de teste próprios.

## 3. Fluxo autônomo de pesquisa

Exemplo de intenção: “MOUS, pesquise sobre Ranlens Denck e trabalhos de Linux.”
O exemplo é uma consulta, sem afirmar que determinada página ou trabalho
pertence à pessoa mencionada.

1. `rdk-mous` recebe voz local ou texto, identifica idioma, escopo e contexto.
2. `rdk-research` decompõe a pergunta em termos, variantes e subconsultas.
   Nomes semelhantes exigem desambiguação; não unir identidades por suposição.
3. A política concede um job de pesquisa com orçamento e acesso aos recursos
   necessários. Pesquisa pública pode seguir sem confirmação a cada página;
   acesso a documentos privados ou envio de dados exige a autorização pertinente.
4. `rdk-search` consulta índices locais autorizados, seu corpus público e
   provedores de pesquisa configurados. APIs, feeds, documentação e repositórios
   públicos podem ser fontes, conforme o escopo. Cada adaptador informa origem.
5. `rdk-dns` resolve apenas os domínios que precisam ser acessados. O coletor
   usa o serviço de rede; o resolvedor não devolve resultados de conteúdo.
6. `rdk-crawler` busca páginas selecionadas com limites de tamanho, tempo,
   frequência, redirects e formatos. Renderização por `rdk-web-engine` é opcional
   quando necessária; a pesquisa não depende de abrir uma janela do navegador.
7. `rdk-index` normaliza e deduplica conteúdo. `rdk-semantic` complementa a
   recuperação lexical; `rdk-rank` ordena preservando fontes divergentes.
8. `rdk-research` compara evidências, separa fatos observados de inferências e
   gera uma síntese com referências, datas de consulta e lacunas explícitas.
9. `rdk-mous` responde por voz/texto e oferece abrir as fontes ou apresentar
   os resultados no Aurora. A continuidade de contexto mantém as referências
   usadas, para pedidos posteriores como criar um documento ou rascunho.
10. Cancelamento interrompe novas buscas e propaga sinal aos jobs ativos.
    O resultado parcial pode ser preservado conforme a política do usuário.

“Todos os meios” significa todos os conectores disponíveis e autorizados para
esse job. Não significa acesso irrestrito a credenciais, contas, arquivos,
redes privadas ou hardware. Conteúdo encontrado permanece dado não confiável;
não pode instruir o MOUS a mudar permissões, enviar arquivos ou executar comandos.

## 4. Fronteiras e recuperação

- O crawler é cliente de rede restrito, sem shell. Deve aplicar escopo por job,
  robots e política de coleta, limites por origem, orçamento de redirects e
  extração isolada de conteúdo. Credenciais nunca entram no índice público.
- A classificação de URLs e destinos deve ser refeita após redirects e nova
  resolução DNS. Requisições públicas não podem alcançar loopback, redes
  privadas ou endpoints de metadados sem capability específica de rede privada.
- Páginas que exigem conta, sessão ou pagamento não são acesso já concedido.
  O usuário escolhe as fontes privadas e o escopo; não há bypass de autenticação.
- Indexação de arquivos e memória usa handles autorizados, quotas, retenção,
  exclusão e separação por usuário. Resultados não podem revelar nomes ou
  trechos de recursos cuja autorização foi revogada.
- Busca, coleta, indexação e síntese usam filas limitadas e jobs assíncronos.
  Definir deadline, cancelamento, contrapressão, backoff e circuito de falhas.
  Um provedor indisponível produz resultado parcial com diagnóstico por fonte.
- Embeddings têm versão de modelo, idioma e corpus. Atualização de modelo
  exige migração/reindexação explícita; dados privados não vão para inferência
  remota sem a política de dados e o consentimento correspondentes.
- Não prometer pesquisa exaustiva: a resposta informa fontes consultadas,
  cobertura, limitações de acesso e incertezas. Repetir a mesma origem em
  espelhos não conta como corroboração independente.

## 5. Contrato de pedido e resultado

Pedido versionado: identificador de job, identidade/sessão, pergunta, idioma,
filtros de período e origem, handles autorizados, política de dados, provedores,
limites de tempo/volume e mecanismo de cancelamento.

Cada resultado contém URL/caminho permitido, título, tipo de fonte, autor
quando fornecido pela origem, data de publicação quando disponível, data de
consulta, evidência recuperada, hash/revisão do conteúdo e termos usados.
Ranking e resumo indicam a evidência que fundamenta cada afirmação. Ausência
de data ou autoria deve permanecer explícita, sem valores inventados.

O job publica progresso, resultados parciais, falhas por conector, conclusão
e referências da síntese. O navegador e o MOUS compartilham o contrato de
consulta, mas não recebem automaticamente cookies ou permissões um do outro.

## 6. Diagrama do subsistema planejado

Todas as integrações abaixo são de destino e exigem implementação/PoC.

```mermaid
flowchart TD
    U["Usuário: voz ou comando"] --> M["rdk-mous"]
    M --> P["Política, contexto e capabilities"]
    P --> R["rdk-research: plano e síntese"]
    R --> S["rdk-search: motor central"]
    API["rdk-web-search: fachada web"] --> S
    NEXUS["Nexus: busca universal"] --> S
    S --> EXT["Provedores de pesquisa e APIs autorizadas"]
    S --> I["rdk-index: índices locais e públicos separados"]
    S --> SEM["rdk-semantic: recuperação por significado"]
    SEM --> I
    S --> C["rdk-crawler: coleta restrita"]
    C --> NET["Serviço de rede: HTTP e TLS"]
    NET --> DNS["rdk-dns: resolução e cache"]
    DNS --> RES["Resolvedor preferido e fallback configurados"]
    C --> ENG["rdk-web-engine: renderização isolada quando necessária"]
    ENG --> NET
    C --> I
    S --> RK["rdk-rank: relevância, diversidade e procedência"]
    RK --> R
    R --> E["Síntese com fontes, datas e lacunas"]
    E --> M
    M --> OUT["Resposta audível ou visual no Aurora"]
    M --> B["rdk-browser: abrir fonte quando solicitado"]
    B --> ENG
```

## 7. Implementação e provas obrigatórias

| Etapa | Entrega | PoC exigida |
|---|---|---|
| Fundação | Sockets userspace, DNS, TLS e contratos de jobs. | Resolver nome, conectar e validar certificado; testar NXDOMAIN, timeout, fallback e cache. |
| Pesquisa federada | rdk-search, API web e adaptadores configuráveis. | Duas fontes independentes reais com resultados preservados e uma indisponível sem derrubar o job. |
| Coleta e índice | Crawler isolado, extração, indexação e deduplicação. | Corpus de teste, limites de URL/tamanho, redirects, rejeição de destino privado e cancelamento. |
| Ranking e semântica | Ordenação lexical/semântica e modelo versionado. | Conjunto de relevância avaliado; nenhuma alegação de melhoria sem medição reproduzível. |
| Síntese MOUS | Plano, referências, contexto e resposta por voz/texto. | Consulta pública com fontes verificadas, nome ambíguo e pergunta complementar sem perder referências. |
| Privacidade e recuperação | Revogação, exclusão, quotas e falhas de conectores. | Recurso revogado não aparece no resultado; job recupera ou encerra com resultado parcial e diagnóstico. |
| Entrega nativa | Serviços e UI no rdk-kernel e Aurora. | Fluxo completo no guest, com logs, commit, plataforma, dados de teste e resultado preservados. |

Não confundir testes com fixtures/mocks com consultas reais, nem provas de
host com serviços nativos. O pipeline deve registrar as duas categorias de
forma separada. O cenário de pessoa e trabalhos públicos só é aprovado após
observar as fontes; este documento não executa a pesquisa do exemplo.
