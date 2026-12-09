Trabalhe no repositório rsdenck/rdk-os. Implemente o primeiro incremento
do RDK Aurora com QML para a interface visual e Rust para a lógica da
sessão, os estados da interface e a integração com serviços nativos.

O RDK OS é um sistema operacional independente com microkernel próprio.
O Aurora tem compositor e serviços próprios. A edição Desktop vem
primeiro. O ambiente inicial de desenvolvimento é Linux no Proxmox,
e o alvo nativo é o RDK OS em QEMU RV64.

1. Inspecione o projeto antes de editar

Leia AGENTS.md, ROADMAP.md, docs/desktop.md e qa.md quando existirem.
Inspecione o workspace, o backend gráfico, a animação existente da logo
e os contratos de IPC e serviços. Reutilize o código que já funciona.
Execute as verificações existentes e preserve alterações locais.

2. Defina a fronteira entre QML e Rust

Use Qt Quick e arquivos .qml originais para layout, estilos, transições,
foco e animações. Exponha às telas propriedades observáveis, sinais e
invocações tipadas por uma ponte compatível com a versão do Qt escolhida.

Mantenha em Rust o estado da sessão, os modelos de dados, a validação
de comandos e os clientes dos serviços. O núcleo Rust deve compilar e
ser testável sem Qt. Restrinja a dependência de Qt à camada de integração.
Se a ponte exigir C++, use-o apenas na integração e documente a escolha.

Mantenha a interface responsiva durante chamadas de serviço. Exponha
estado de carregamento, indisponibilidade e erro. A autorização pertence
aos serviços nativos. O QML exibe a decisão e envia a intenção do usuário.

3. Implemente o primeiro protótipo funcional

Crie ou reutilize uma área de protótipo no workspace. Se ainda não
houver uma convenção adequada, use prototypes/aurora-qml/.

Implemente três componentes:

a. Um dock de vidro fumê com foco por mouse e teclado e indicador
   laranja do item ativo.

b. O símbolo circular oficial no launcher. Preserve o arco branco e
   os quatro segmentos de img/rdk_logo_unica.webp. Ao receber foco,
   faça um reflexo laranja percorrer a borda interna uma vez. Se já
   existir uma máquina de estados da animação em Rust, reutilize-a.
   Fora de foco ou invisível, o ícone deve ficar estático.

c. Um painel do AUTONOMOUS com esfera de água em movimento suave.
   Modele os estados repouso, ouvindo, processando, aguardando aprovação,
   executando, falando e falha. No protótipo, identifique os eventos
   demonstrativos. Na integração nativa, use eventos reais para atualizar
   o painel. Os estados de escuta e fala devem reagir ao áudio quando
   houver um serviço de voz integrado.

Use grafite #0B0B0D, branco frio #F3F7FC e laranja DENCK #FF6A00 em
pequenos detalhes do sistema. Reserve o violeta #A99BFF ao AUTONOMOUS.
Use reflexo prateado fino, transparência controlada e texto legível.
Comece com gradientes e opacidade. Ofereça movimento reduzido e pause
animações quando o painel estiver invisível.

Use WhiteSur Dark e o Main.qml do Sugar Candy como referências visuais.
Escreva os componentes do Aurora do zero, com layout e iconografia
próprios. Preserve img/rdk-os.webp como banner institucional do README.

4. Valide a integração com Rust

Ligue uma interação completa: acionar “Verificar serviços” no painel,
enviar a solicitação tipada ao Rust e exibir o estado retornado. Reuse
service.status se o contrato estiver disponível. Se o caminho nativo
ainda faltar, use uma fonte de demonstração explicitamente identificada
e registre a dependência que falta para conectar o serviço real.

Teste em Rust as transições de estado, o tratamento de erro e a
indisponibilidade do serviço. Teste na interface a navegação por teclado,
o reflexo do launcher e a atualização do painel após uma resposta Rust.
Documente os comandos para compilar, executar e testar o protótipo.

5. Defina o caminho para execução nativa

Faça um inventário do que falta para executar Qt Quick no convidado.
Considere o runtime C++, o loop de eventos e os recursos de plataforma
exigidos pela versão do Qt selecionada. Avalie uma integração QPA com
o compositor, a entrada e a apresentação de quadros do Aurora. Comece
pela possibilidade de renderização 2D por software e documente o custo.

Se a base nativa já permitir a prova, faça uma janela QML mínima com
estado vindo de Rust abrir dentro do QEMU RV64, receber teclado e
mostrar uma atualização visual. Caso contrário, entregue o protótipo
funcional no host e registre as dependências concretas do porte.
Mantenha Qt e QML fora do caminho criticamente necessário ao boot.

6. Entrega

Entregue o código, os testes e uma captura do protótipo. Informe onde
cada cenário rodou. Para considerar QML nativo entregue, exija captura
da janela renderizada pelo convidado, entrada funcional e evidência
do estado atualizado por Rust. Registre no ROADMAP.md apenas o que
foi comprovado. Escreva em português claro, sem travessões na prosa,
e deixe as mudanças prontas para revisão local.
-----
Primeiro resultado esperado: um dock que reage ao foco e um painel do AUTONOMOUS que muda de estado a partir do Rust. Isso valida a arquitetura QML + Rust antes de assumir o custo de portar o Qt para o desktop nativo.
