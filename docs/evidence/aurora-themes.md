# Aurora: referência oficial e temas

Código testado: f3ce2bdcae51f64301d2b0d0f31bb779ebb3daa22b8d1ae2973c428601fbc070. Data: 2026-12-13.
Ambiente: host Debian 12, Qt 6.4.2, plataforma offscreen, backend software.
Referência: graf/SISTEMA_GRAFICO.md e graf/aurora-telas-montagem.png.

Reprodução:

```bash
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software /usr/lib/qt6/bin/qmltestrunner -input graf/Aurora/tests
rustc --edition=2021 --test graf/Aurora/core.rs -o /tmp/aurora-core-tests
/tmp/aurora-core-tests
```

Dependências: módulos Qt Quick/Controls/Window/Templates/WorkerScript,
Qt.labs.folderlistmodel, QtTest e ferramentas Qt. O host inicialmente não
possuía FolderListModel; foi instalado e incluído na CI. O teste falhou de
forma explícita antes da instalação, depois passou. A captura QtTest salva
arquivo mas não devolve booleano; a asserção incorreta foi removida e os
arquivos de imagem foram inspecionados separadamente.

| Critério | Resultado |
|---|---|
| Original | Mantém strings de cores originais sem transformação |
| Laranja | Recolore luzes e ondas, preservando alfa |
| Nome inválido de tema | Recusado, sem alterar seleção válida |
| Desktop nos dois temas | Main.qml carrega e alterna sem falha no teste |
| Capturas | Inspeção visual mantém composição, vidro, dock e proporções |
| Núcleo Rust fornecido | 1 teste aprovado |

QtTest: 5 aprovações, nenhuma falha. Log preservado em aurora-themes/qt-test.log.
Capturas: [Original](aurora-themes/original.png) e [Laranja](aurora-themes/laranja.png).

Limitações: prova no host QML, sem compilar/validar a ponte C++ nesta entrega.
O teste de temas não executa voz, e-mail, serviços guest nem comprova execução
no rdk-kernel. A seleção de tema ainda dura somente a sessão. Implementação
fornecida depende de /proc, Vosk/Python, parecord e espeak no host; substituir
por serviços RDK e portar Qt/compositor/entrada continuam pendentes.
O pacote distribuído anterior ainda exige migração para esta referência.
A CI foi ampliada para testar temas e preservar as capturas; resultado pendente.
