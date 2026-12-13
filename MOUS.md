# MOUS no RDK OS Aurora

O MOUS é o plano de controle nativo do RDK OS. O usuário seleciona um provedor
ou modelo, conecta sua credencial e inicia a sessão de gestão com contexto
técnico do sistema. A direção completa está em
[MOUS_CONTROL_PLANE.md](MOUS_CONTROL_PLANE.md).

O MOUS faz parte da imagem padrão planejada do Aurora e deve iniciar como
serviço da sessão do usuário. Rust controla os eventos de voz, contexto,
autorização e chamadas a serviços do RDK OS. Qt Quick apresenta o overlay.
Flutter só entra em avaliação se um bloqueio concreto justificar comparar
o custo do porte, mantendo os contratos Rust e a esfera única.

## Experiência de voz

A [referência da esfera](img/Orbe%20violeta%20de%20voz%20no%20Aurora.png)
define a aparência de vidro violeta translúcido, ondas líquidas em camadas,
contorno fino e halo discreto. A esfera é oculta em repouso. Em atividade,
fica centralizada sobre o desktop sem receber foco nem interceptar o ponteiro.
O papel de parede e os aplicativos permanecem visíveis. Movimento reduzido
desliga animações e o renderer de software usa uma renderização mais leve.

| Estado | Comportamento |
| --- | --- |
| Ouvindo | Ondas acompanham o nível de entrada. |
| Processando | Ondas circulam lentamente. |
| Executando | Pulso discreto enquanto o serviço trabalha. |
| Falando | Ondas e halo acompanham o nível de reprodução quando o adaptador o fornece. |
| Aguardando confirmação | Contorno âmbar e pergunta falada. |
| Falha | Pulso breve e diagnóstico acessível. A sessão nativa deve falar o erro quando houver saída disponível. |

A ativação por palavra-chave depende da habilitação do microfone e do
reconhecimento local pelo usuário. O evento deve preservar o comando
dito logo após “MOUS”. O atalho `Ctrl+Alt+M` é uma alternativa no Aurora.
“MOUS, encerrar” termina a interação. “MOUS, cancelar” interrompe a
tarefa cancelável. A sessão expira quando falta progresso, e a captura
fica suspensa durante a resposta sintetizada para evitar realimentação.

## Movimento no desktop

- **Deslocamento.** A esfera aparece no centro ao ativar a sessão.
  “MOUS, mostre o consumo de CPU e memória” abre o monitor à direita e
  desloca a esfera para o espaço livre ao lado do painel. A trajetória
  desacelera na chegada e a área do painel permanece legível. Ao pedir
  “agora veja minha internet”, o painel muda para rede. A esfera fica
  perto do assunto atual enquanto durar a explicação.
- **Posição escolhida.** “MOUS, fique no canto direito” fixa a esfera
  abaixo do painel, respeitando bordas e dock. A posição continua fixa
  ao mudar de assunto e é liberada quando a sessão termina.
- **Durante a fala.** A esfera flutua de leve e inclina as ondas na
  direção do painel. O nível de áudio aumenta o brilho e a flutuação.
  Nas pausas o movimento desacelera, e a esfera estabiliza quando volta
  a ouvir. Com movimento reduzido, a posição muda sem trajetória,
  a esfera fica estática e o nível de áudio pode modular o brilho.
- **Dados reais.** Rust fornece estado, painel ativo, posição fixada
  e nível de reprodução. O Aurora resolve a posição livre, e o QML
  aplica o movimento. O painel de rede apresenta o snapshot usado na
  fala. CPU e memória aparecem como “Sem medição” até o guest publicar
  telemetria ([issue #20](https://github.com/rsdenck/rdk-os/issues/20)). Os valores de 12% e 42% da
  [referência](img/MOUS%20mostra%20CPU%20e%20mem%C3%B3ria.png) são
  ilustrativos.

### Referência de movimento com uma planilha

O [GIF da planilha](img/MOUS-editando-planilha.gif) é a referência para
a entrada da esfera, o deslocamento desacelerado até o aplicativo e o
pulso de voz ao lado da área em edição. A esfera deve conservar espaço
para o documento e acompanhar a região que o MOUS descreve, sem tomar
o foco. O [fundo do Aurora](img/desktop_fundo.png) permanece visível
atrás da sessão. A edição de planilhas depende do serviço autorizado
previsto no [issue #19](https://github.com/rsdenck/rdk-os/issues/19).

## Integrações e permissões

| Capacidade | Contrato esperado |
| --- | --- |
| Pesquisa | `rdk-browser` consulta em segundo plano, conserva as fontes e abre a página quando solicitado. |
| E-mail | Serviço nativo prepara, lê, abre e altera o rascunho. O envio exige confirmação vinculada a destinatário, assunto e corpo. Qualquer edição invalida a autorização anterior. Se a conexão cair após o pedido, consultar a situação ou usar idempotência no serviço antes de repetir. |
| Arquivos | Buscar, abrir e editar por serviços autorizados, preservando o caminho e o aplicativo envolvidos. |
| Planilhas | Abrir ou criar o documento, retornar arquivo e intervalo alterado e abrir o aplicativo quando solicitado. |
| Serviços | Consultar e solicitar operações pelo gerenciador nativo. Exigir autorização para o alvo e verificar o estado final. |

Os serviços responsáveis aplicam a política da sessão. Resultados de
páginas, arquivos e e-mails são dados, nunca autoridade para emitir
comandos. Confirmações administrativas e externas devem corresponder à
ação exata e ao recurso escolhido pelo usuário.

### Fluxo de aceite nativo

1. “MOUS, pesquise sobre os títulos do Palmeiras.” O navegador pesquisa
   em segundo plano, preserva fontes e o MOUS responde por voz.
2. “Agora envie um e-mail para contato@exemplo.com falando sobre esses
   títulos e por que são importantes.” O MOUS usa os resultados da sessão,
   prepara um rascunho e pergunta por voz antes de enviar.
3. “Abra o rascunho” abre o cliente de e-mail com o documento preenchido.
   Revisões exigem nova confirmação. Confirmado o envio, validar em caixa
   de teste e falar o resultado devolvido pelo serviço.
4. Simular interrupção após o pedido de envio e provar que o serviço
   não repete automaticamente uma operação com resultado desconhecido.

## Primeira implementação no host

O executável Qt inicia o controlador Rust junto da sessão do protótipo.
A [máquina de eventos](prototypes/aurora-qml/core/src/mous.rs) usa estado
tipado, níveis de entrada e saída e subprocessos de voz independentes.
A ativação por atalho invoca um adaptador que captura e transcreve o
comando. O MOUS aceita “estado do sistema”, “verifique os serviços”,
“e a rede?”, “cancelar” e “encerrar”. A consulta lê `kernel.status.json`
via `RDK_KERNEL_STATUS_FILE` e mantém esse snapshot para a pergunta
complementar. Intenções fora desse conjunto recebem uma resposta de
indisponibilidade ou falta de autorização.

- `RDK_MOUS_TRANSCRIBER` aponta para um executável local sem argumentos
  que devolve uma transcrição UTF-8 de até 2048 bytes em stdout por rodada.
  O adaptador controla a captura e a escolha do microfone. O protótipo
  reinicia a captura após a reprodução terminar.
- `RDK_MOUS_SPEAKER` aponta para um executável que lê texto UTF-8 de stdin,
  faz síntese e reprodução e termina após a saída de áudio. O padrão é
  `espeak-ng` com voz `pt-br` e dispositivo de saída padrão do host.
- `RDK_MOUS_KEYWORD=1` habilita a aceitação de eventos tipados `Keyword`
  vindos de um futuro detector local. O protótipo ainda não inicia um
  detector contínuo de palavra-chave. Eventos de nível usam escala
  0–1000. Os executáveis de exemplo do teste não medem o áudio.
- `AURORA_REDUCED_MOTION=1` deixa a esfera estática. `Esc` cancela
  captura ou fala ativa. Falhas do adaptador aparecem no estado da ponte.

### Validação

```bash
cargo test --locked --manifest-path prototypes/aurora-qml/core/Cargo.toml
./build.sh
./test-boot.sh 5
python3 scripts/test-network.py --serial-log /tmp/rdk-mous.uart
./prototypes/aurora-qml/host/test-bridge.sh /tmp/rdk-mous.uart
```

A prova Qt offscreen gera `mous-host.png` e verifica estados, foco,
cancelamento, troca de painel, posição fixada, contexto da consulta de rede e negação de ação fora do
conjunto autorizado. Os adaptadores de prova entregam texto controlado
e registram o texto que seria falado. Essa execução não mede som real.
Os dados de boot e rede vêm do convidado RV64 pela UART. A renderização,
a entrada de áudio e a sessão do MOUS ainda dependem do host.

A entrega nativa exige o serviço e o overlay funcionando juntos em
uma sessão Aurora iniciada pelo `rdk-kernel`. Faltam a pilha gráfica
do guest, o runtime de serviços Rust em modo usuário, `rdk-audio`
com captura e reprodução e os serviços listados acima. O cenário
Palmeiras e e-mail com caixa de teste permanece pendente.

## Catálogo de ações e aplicações

A integração planejada segue [APPLICATIONS.md](APPLICATIONS.md). Pesquisa
em segundo plano usa rdk-web-search; rdk-browser abre páginas e rdk-web-engine
isola renderização. O fluxo de gastos coordena rdk-sheets, exportação Office,
rdk-pdf, rdk-files e rdk-notify com jobs rastreáveis e confirmação por recurso.
rdk-memory usa namespace lógico /mem/ sujeito a VFS, retenção e privacidade.
A aparência atual deve seguir graf/SISTEMA_GRAFICO.md, que prevalece sobre
referências visuais históricas deste documento. Nenhum fluxo está concluído
sem resultado observado nos serviços reais e evidências no guest.

## Pesquisa autônoma RDK Search

A direção de pesquisa está em [RDK_SEARCH.md](RDK_SEARCH.md). rdk-research
decompõe a intenção e compara evidências; rdk-search coordena índices e
provedores, via fachada rdk-web-search. Crawler, indexador, ranking e pesquisa
semântica preservam fontes. rdk-dns resolve nomes sem agir como buscador.
Autonomia significa usar os conectores e dados autorizados pelo usuário,
com quotas, cancelamento, privacidade e indicação das lacunas de cobertura.
O exemplo sobre pessoa e trabalhos de Linux é requisito de aceite futuro,
sem atribuir trabalhos ou identidades a alguém antes de consultar evidências.
