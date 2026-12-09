# RDK OS - Desktop Edition

## Visão Geral

O RDK OS Desktop Edition é a versão para workstation/desktop do sistema operacional AI-First. Enquanto a edição Server foca em serviços de backend e gateway de IA, a edição Desktop proporciona:

- Ambiente gráfico RDK Aurora
- Assistente de IA integrado
- Aplicações nativas para produtividade
- Integração com provedores de IA (OpenAI, Anthropic, Gemini)
- Experiência otimizada para hardware RISC-V 64-bit

## Arquitetura do Desktop

### Camadas do Sistema

1. **Microkernel (M001-M006)**: Núcleo em Rust `no_std`, M-mode no QEMU virt, trap handling, processos e contexto de troca
2. **Subsistema de Memória**: Alocador de páginas físicas, estrutura Sv39, isolamento de memória
3. **Subsistema de Processos**: PCB, PID, scheduler round-robin, syscalls (write, exit)
4. **Subsistema de IA (M007)**: rdk-ai-core, rdk-ai-gateway, adaptadores OpenAI/Anthropic/Gemini
5. **Subsistema de Desktop (M013-M014)**: RDK Aurora environment, assistant integrado

### Identidade Visual

- **Theme**: RDK Aurora - cores `#1a1a2e`, `#16213e`, `#f0f0f0`
- **Logo**: rdk-os.webp (já adicionada no README.md)
- **Cursor**: Aurora white cursor
- **Wallpaper**: Aurora gradient background

## Componentes do Desktop

### RDK Aurora (M013)

O ambiente desktop visual do RDK OS.

- **Status**: ⏳ Pendente
- **Objetivo**: Implementar ambiente gráfico com identidade visual RDK Aurora
- **Dependências**: rdk-kernel, rdk-ai-core, rdk-ai-gateway
- **Entregáveis**:
  - Gerenciador de janelas
  - Barra de tarefas
  - Menu de aplicações
  - Configurações do sistema

### RDK Assistant (M014)

Assistente de IA integrado ao desktop.

- **Status**: ⏳ Pendente
- **Objetivo**: Assistente de IA integrado ao ambiente desktop
- **Dependências**: rdk-ai-core, rdk-ai-gateway
- **Entregáveis**:
  - Ativação por atalho (hotkey)
  - Contexto da aplicação atual
  - Histórico de conversas
  - Integração com provedores de IA

## API de Integração Desktop

### Syscalls Disponíveis

| Syscall | Descrição |
|---------|-----------|
| `write` | Escrita no terminal/console |
| `exit` | Terminação de processo |
| `brk` | Alocação de memória heap |
| `open` | Abrir arquivo |
| `read` | Ler de arquivo/dispositivo |
| `ai_query` | Query ao núcleo de IA |

### Integração com IA

O desktop suporta queries em tempo real aos provedores de IA:

```rust
// Exemplo de uso do asistente desktop
use rdk_ai_core::send_request;

let request = AiRequest {
    session_id: "desktop-1".into(),
    input_type: "text".into(),
    content: "Qual é a previsão do tempo?".into(),
};

let response = send_request("openai", "sk-sua-chave", &request).await;
println!("{}", response.content);
```

## Roadmap Relacionado

| Marco | Título | Status | Descrição |
|-------|--------|--------|-----------|
| M013 | RDK Aurora Desktop | ⏳ Pendente | Ambiente desktop com identidade visual RDK Aurora |
| M014 | RDK Assistant | ⏳ Pendente | Assistente de IA integrado ao desktop |
| M015 | RDK OS Desktop Release | ⏳ Pendente | Release completo do RDK OS Desktop |

## Dependências

O Desktop Edition depende das seguintes crates:

```toml
[dependencies]
rdk-ai-core = "0.2.0"
rdk-ai-gateway = "0.2.0"
rdk-kernel = "0.1.0"
thiserror = "1"
log = "0.10"
serde = { features = ["derive"], version = "1" }
```

## Build do Desktop

```bash
# Build do kernel
cargo build -p rdk-kernel

# Build da AI core
cargo build -p rdk-ai-core

# Build do gateway
cargo build -p rdk-ai-gateway

# Build do desktop (futuro)
# cargo build --features desktop
```
