# Aurora Desktop • prévia nativa

Aplicação Qt 6 para o host Linux. Use uma sessão gráfica local ou VNC como usuário comum, por exemplo no Zorin. Não instala o sistema operacional nem substitui a sessão do host. O protótipo usa QML, uma ponte Qt em C++ e uma biblioteca Rust sem crates externos. Os componentes MousOrb e DockGlyph, o fundo e o símbolo são derivados do projeto rsdenck/rdk-os. Veja LICENSE.

## Abrir a interface

No diretório Aurora extraído, em Debian 12 ou Ubuntu 24.04 com os repositórios correspondentes, instale os módulos disponíveis para sua distribuição.

```bash
sudo apt install qml-qt6 qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-window qml6-module-qtquick-templates qml6-module-qtqml-workerscript qml6-module-qt-labs-folderlistmodel
bash run.sh --qml
```

## Compilar com Rust

Mantenha os módulos QML acima. O modo compilado dispensa o lançador qml-qt6.

```bash
sudo apt install rustc g++ pkg-config qt6-base-dev qt6-base-dev-tools qt6-declarative-dev espeak-ng
bash run.sh
```

Nas execuções seguintes use ./aurora. Se a sessão VNC estiver sem aceleração, execute QT_QUICK_BACKEND=software ./aurora. O script testa a validação dos valores antes de compilar. A compilação integrada ainda precisa de validação em Linux com ferramentas de desenvolvimento.

## Explorar

* F11 alterna tela cheia. Esc sai do modo exclusivo da esfera. Ctrl+M ou clique na esfera abre a entrada de texto. Digite e pressione Enter.
* Experimente "ocultar", "abrir planilha", "planilha linha 2 480", "hora", "CPU", "rede", "área 2", "arquivos", "fechar arquivos" e "restaurar". O interpretador local usa palavras-chave. Não há captura de voz ou modelo de linguagem. A fala opcional usa espeak-ng. A pulsação é visual.
* O símbolo circular abre o menu. Arraste pelos títulos. Duplo clique maximiza. Reabra janelas minimizadas pelo menu. Cada aplicativo tem uma instância, movida para a área atual ao ser chamada. Os painéis à direita minimizam as outras janelas.
* Arquivos navega em pastas e indica o tamanho de arquivos. O terminal aceita os mesmos comandos do MOUS e clear, sem shell. A planilha permite editar quatro despesas e recalcula o total ao confirmar a edição.
* No modo Rust, Salvar substitui a linha de quatro valores em ~/.local/share/rdk-aurora/despesas.csv. CPU, RAM e recepção agregada vêm de /proc do host. O modo QML mantém os valores em memória, começa na pasta da interface e omite dados do host.
* A gravação é uma execução QML automatizada. roteiro.txt contém o Timer usado para captura, inserido antes da última chave de Main.qml com a pasta frames criada no diretório de trabalho. Não é necessário para usar o desktop.

## Temas oficiais

Preferências permite alternar Aurora Original e Aurora Laranja. O tema
Original preserva as cores fornecidas; Laranja recolore luzes e ondas, mantendo
o layout. A seleção atual dura a sessão. O padrão oficial está em
../SISTEMA_GRAFICO.md; a integração ao guest permanece no roadmap principal.

Teste headless dos temas (requer qml6-module-qttest):

```bash
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software /usr/lib/qt6/bin/qmltestrunner -input tests
```
