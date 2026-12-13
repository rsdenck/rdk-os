# SISTEMA GRÁFICO : RDK OS

> **STATUS: OFICIAL.**
> Este documento define o **padrão gráfico oficial do RDK OS**. Toda interface,
> ícone, movimento e integração visual do RDK OS deve seguir esta especificação.
> O ambiente visual oficial é o **Aurora Desktop**. Alterações neste padrão exigem
> revisão explícita e nova versão deste documento.

- **Versão:** 1.1
- **Data de referência:** 2026-12-13
- **Produto:** RDK OS : ambiente **Aurora**
- **Assinatura de janela:** `RDK OS  •  Aurora`

---

## 1. Identidade oficial

| Item | Definição |
|------|-----------|
| Ícone oficial | `oficial_aurora_desktop.ico` |
| Formatos | multi-resolução: 256, 128, 64, 48, 32, 16 px, com transparência |
| Derivados | `assets/aurora-icon.png` (256) e cópias em `hicolor/{16..256}/apps/aurora.png` |
| Nome de exibição | `RDK OS Aurora` |
| Classe de janela | `WM_CLASS = "aurora"`, `StartupWMClass=aurora` |
| Mascote / núcleo | Esfera **MOUS** |

O arquivo `.ico` é o **único ícone oficial**. É proibido substituí-lo por PNG
quadrado opaco, captura de tela ou qualquer símbolo improvisado.

---

## 2. Princípios visuais

1. **Escuro e profundo**, luminoso por emissão (brilho e gradientes), não por sombras duras.
2. **Vidro sutil (glassmorphism)**: superfícies translúcidas + borda de 1px branca de baixa opacidade.
3. **Movimento vivo e contínuo**: respiração da esfera, ondas de fundo e órbita nunca param.
4. **Linha fina monocromática** nos glifos do dock; o ícone oficial é a única exceção colorida.
5. **Acessibilidade**: todo controle tem nome/descrição acessível e atalho de teclado.

---

## 3. Paleta oficial

### 3.1 Fundo e Aurora
| Token | Cor | Uso |
|-------|-----|-----|
| `space.base` | imagem `desktop_fundo.png` | fundo estático base |
| `aurora.violet` | `#8A4DFF` | onda/brilho aurora |
| `aurora.blue` | `#5A78FF` | segunda camada aurora |
| `aurora.lilac` | `#A982FF` | realce de onda |
| `aurora.veil` | `rgba(20,10,50,0)` | borda de fade das ondas |

### 3.2 Acento de ação (laranja)
| Token | Cor | Uso |
|-------|-----|-----|
| `accent` | `#FF8936` | ação/indicadores |
| `accent.hover` | `#FFAB69` | hover |
| `accent.deep` | `#FF892D` | barra de app aberto |
| `accent.line` | `#FF903B` | borda/destaque ativo |

### 3.3 Texto e linha
| Token | Cor | Uso |
|-------|-----|-----|
| `text.primary` | `#FFFFFF` (alfas 0x14/0x26/0x33/0x59) | texto e camadas de vidro |
| `text.strong` | `#DFE8F5` | títulos/realce |
| `text.secondary` | `#BAC7D8` / `#ACBCCC` | apoio |

### 3.4 Status
| Token | Cor | Uso |
|-------|-----|-----|
| `status.active` | `#8EF0C0` | LED/detecção ativa |
| `status.idle` | `#3A4757` | LED apagado |
| `mous.contour` | `#DDC8FF` | contorno da esfera |
| `mous.warn` | `#FFD28C` | aguardando aprovação |
| `mous.fail` | `#F2A1D4` | falha |

---

## 4. Métricas

| Elemento | Valor |
|----------|-------|
| Janela padrão | 1360 × 768 |
| Janela mínima | 940 × 620 |
| Dock (pílula de vidro) | 464 × 68, raio 34, centralizada, `y = altura-84` |
| Botões do dock | 54 × 50, raio 16 |
| Glifos do dock | 28:31 px |
| MOUS (esfera) | ~15% da largura (máx. 200 px) |
| Respiração da esfera | ±1,8% em repouso, até +6% com áudio |
| Ondas Aurora | 6 camadas senoidais, passo 18 px, ~20 fps |
| LEDs de detecção | 8 px, raio 4, espaçamento 14 |
| Botão de microfone | 58 × 58, raio 29, acima do dock |
| Indicador de app aberto | barra 22 × 3, `#FF892D` |

---

## 5. Componentes oficiais

### 5.1 Dock
- Conteúdo **fixo**: `[-1, 3, 8]` → **launcher**, **Preferências**, **MOUS**.
- O **launcher** exibe o **ícone oficial**.
- Aplicativos restantes ficam no **menu grade 9** (8 apps + "Só MOUS"):
  Visão geral, Arquivos, Terminal, Preferências, Planilha, Relógio, Monitor, Rede.

### 5.2 MOUS (orbe)
- Estados: **Repouso, Ouvindo, Falando, Executando, Falha**.
- Sempre vivo: respiração + deriva lenta; anel orbital com satélite.
- A inclinação acompanha o ponteiro do mouse.
- **Nível de entrada** (microfone) e **nível de saída** (fala) modulam escala/ondas.

### 5.3 Ondas Aurora
- `Waves.qml`: fundo animado em Canvas, intensidade e velocidade ligados à atividade.
- Roxo/violeta translúcido sobre base escura; **nunca opaco**.

### 5.4 Detecção e voz
- LEDs em tempo real: **mouse / teclado / mic**.
- Botão de microfone (ou **F9**): escuta com **Vosk PT offline** + `parecord` 16 kHz mono.
- Barra de nível sob o botão; o parcial aparece durante a fala; o comando é executado ao transcrever.

---

## 6. Tipografia

- Fonte: sans-serif do sistema.
- Títulos de janela: ~23 px, peso *Medium*.
- Corpo: 12:14 px. Status: 12 px.
- Voz/fala (opcional): `espeak-ng -v pt-br`.

---

## 7. Interação e atalhos

| Atalho / Gesto | Ação |
|----------------|------|
| `F9` | ativar microfone |
| `Ctrl+M` | entrada de texto do MOUS |
| `F11` | alternar tela cheia |
| `Esc` | sair de modos especiais |
| Clique na esfera | abrir entrada de texto |
| Duplo clique na esfera | modo "Só MOUS" |
| Arrastar título | mover janela; duplo clique maximiza |
| Clique no símbolo do dock | abrir menu de aplicativos |

Comandos PT reconhecidos (exemplos): `ocultar`, `abrir planilha`, `planilha linha 2 480`,
`hora`, `CPU`, `rede`, `área 2`, `arquivos`, `fechar arquivos`, `restaurar`,
`próxima área`, `tela cheia`, `volume`, `brilho`, `fechar tudo`, `silêncio`.

---

## 8. Arquitetura

- **UI:** QML (`qml/`).
- **Ponte nativa:** C++ `Bridge` (`main.cpp`) : voz, ponte Rust, `espeak`.
- **Núcleo:** Rust (`core.rs`), sem crates externos, compilado como `staticlib`.
- **Build:** CMake (Qt6 `Quick/Qml/Gui/Core`). Prévia sem compilar: `run.sh --qml`.

---

## 9. Estrutura do pacote

```
graf/
├── SISTEMA_GRAFICO.md                  # este documento (padrão oficial)
├── Gravação de tela de 2026-12-13 16-20-49.webm   # captura oficial
├── aurora-tela-inicial.png
├── aurora-ondas.gif
├── aurora-telas-montagem.png
├── telas/                              # galeria de estados
│   ├── 00-desktop.png … 08-visao-geral.png
└── Aurora/
    ├── main.cpp            # ponte C++ (voz, Rust, espeak, ícone)
    ├── core.rs             # núcleo Rust (sem crates)
    ├── CMakeLists.txt
    ├── run.sh
    ├── README.md
    ├── roteiro.txt         # Timer de captura
    ├── LICENSE
    ├── assets/
    │   ├── aurora-icon.ico # ÍCONE OFICIAL
    │   ├── aurora-icon.png # derivado 256px
    │   └── rdk-symbol.png
    ├── qml/
    │   ├── Main.qml        # janela, dock, comandos, voz, LEDs
    │   ├── MousOrb.qml     # esfera MOUS
    │   ├── Waves.qml       # ondas Aurora
    │   ├── DockGlyph.qml   # glifos (launcher = ícone oficial)
    │   ├── Glass.qml, Key.qml, Txt.qml, Entry.qml
    │   └── desktop_fundo.png
    └── voice/
        └── mous_listen.py  # Vosk PT offline + parecord
```

---

## 10. Build e execução

Dependências (Debian/Ubuntu/Zorin):

```bash
sudo apt install qml-qt6 qml6-module-qtquick qml6-module-qtquick-controls \
  qml6-module-qtquick-window qml6-module-qtquick-templates \
  qml6-module-qtqml-workerscript qml6-module-qt-labs-folderlistmodel \
  rustc g++ cmake qt6-base-dev qt6-base-dev-tools qt6-declarative-dev \
  qt6-qpa-plugins espeak-ng
```

Prévia QML:

```bash
bash run.sh --qml
```

Build nativo:

```bash
bash run.sh          # testa o núcleo Rust, compila e executa
./aurora             # execuções seguintes
QT_QUICK_BACKEND=software ./aurora   # sessão sem aceleração (VNC)
```

---

## 11. Integração de sistema

- Ícone de janela: `QIcon::fromTheme("aurora")` com fallback em `assets/aurora-icon.png`.
- Ícones: `/usr/share/icons/hicolor/{16,32,48,64,128,256}/apps/aurora.png`.
- Launcher: `/usr/share/applications/aurora.desktop` (`Icon=aurora`, `StartupWMClass=aurora`).

---

## 12. Regras de ouro (não regredir)

1. O ícone oficial é **`oficial_aurora_desktop.ico`** : nunca trocar por PNG quadrado opaco.
2. O dock é **fixo** em `[-1, 3, 8]`; demais apps no menu.
3. O MOUS está **sempre em movimento** (respiração/deriva).
4. Paleta e acento conforme §3; ondas sempre translúcidas.
5. Voz é **offline/local** (Vosk + parecord); nada de nuvem.

---

## 13. Versionamento

| Versão | Data | Nota |
|--------|------|------|
| 1.1 | 2026-12-13 | Dois temas iniciais: Original e Laranja, mantendo a composição oficial. |
| 1.0 | 2026-12-13 | Baseline oficial do padrão gráfico do RDK OS (Aurora). |

---

## 14. Proveniência

Derivado do projeto `rsdenck/rdk-os`; ver `LICENSE`. Este documento e os artefatos
acima constituem o **padrão gráfico oficial do RDK OS**.

## 15. Dois temas iniciais obrigatórios

Aurora Original preserva a referência visual desta especificação. Aurora
Laranja mantém dimensões, dock, ícone, transparência e trajetórias, alterando
a paleta de luz da esfera e das ondas. A seleção fica em Preferências.
Theme.qml centraliza a seleção; laranja não substitui o tema original.
A opção de movimento reduzido continua disponível. Estes temas são de UI;
não implicam que Qt, áudio ou os serviços estejam portados ao rdk-kernel.
