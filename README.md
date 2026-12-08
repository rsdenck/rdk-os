# RDK OS
## Official Product and Architecture Specification

**Document:** RDK-PRODUCT-001  
**Version:** 0.2.0  
**Status:** Official Project Direction  
**Product:** AI-native Operating System  
**Architecture:** Rust Microkernel / RISC-V 64-bit

---

## 1. Product Vision

RDK OS is an AI-native operating system designed for server infrastructure, workstations and desktop computers.

It combines a Rust-based microkernel, isolated userspace services, capability-based security, post-quantum cryptography, cloud AI integration and an independent graphical environment.

The system must remain independent of individual AI vendors and expose a unified platform for applications, services and AI agents.

## 2. Official Product Decisions

| Decision | Official value |
|---|---|
| Product name | RDK OS |
| Product category | AI-native Operating System |
| Kernel | Custom Rust microkernel |
| Initial architecture | RISC-V 64-bit |
| Initial emulator | QEMU virt |
| Development environment | Linux VM on Proxmox VE |
| AI policy | Cloud-first |
| Initial AI providers | OpenAI and Anthropic |
| AI integration | RDK AI Gateway |
| Local inference | Future optional extension |
| Visual identity | RDK Aurora |
| Cryptographic strategy | Hybrid PQC |
| PQC KEM | ML-KEM-768 |
| PQC signature | ML-DSA-65 |
| Editions | Server and Desktop |

## 3. Product Editions

### RDK OS Server

Headless-first operating system for:
- Infrastructure services
- Cloud and virtualization platforms
- AI Gateway hosting
- Remote administration
- Networking and storage
- Workload management
- Security and observability
- Cluster services

### RDK OS Desktop

Graphical operating system for:
- Workstations
- Developer environments
- AI-assisted applications
- Desktop productivity
- System administration
- Local application execution

Both editions share the same kernel, security architecture, package model, service infrastructure and AI contracts.

## 4. RDK AI Platform

### 4.1 Official AI Policy

RDK OS adopts a cloud-first AI policy.

Initial native AI functionality will prioritize remote AI providers. Local inference is not a dependency of the initial platform.

The architecture must support future local inference adapters without requiring changes to the AI Core contracts.

### 4.2 RDK AI Gateway

The RDK AI Gateway is the central service for AI integration.

Responsibilities:
- Provider abstraction
- Model discovery and registry
- Model routing
- Request normalization
- Response normalization
- Streaming
- Session management
- Context management
- Tool calling
- Provider fallback policies
- Usage accounting
- Credential access
- Audit integration

### 4.3 Provider Adapters

Initial adapters:
- rdk-ai-openai
- rdk-ai-anthropic

Future optional adapters:
- Generic OpenAI-compatible APIs
- Other commercial cloud AI providers
- Local inference providers

Provider-specific functionality must be represented through explicit capability interfaces.

The core must not assume that all providers implement identical APIs or features.

### 4.4 AI Core Modules

- rdk-ai-core
- rdk-ai-gateway
- rdk-ai-provider
- rdk-ai-router
- rdk-ai-context
- rdk-ai-tools
- rdk-ai-mcp
- rdk-ai-identity
- rdk-ai-policy
- rdk-ai-usage
- rdk-ai-audit
- rdk-ai-plugin

### 4.5 AI Security

- Encrypted API credentials.
- No hardcoded provider secrets.
- Capability-based tool authorization.
- Explicit approval for privileged actions.
- Sandboxed plugin execution.
- Configurable data classification.
- Configurable provider data policies.
- Usage quotas and rate limits.
- Auditable privileged operations.
- No unrestricted root access for AI agents.

## 5. RDK AI Request Flow

1. An application sends a request to RDK AI Gateway.
2. Gateway identifies the application and session.
3. Identity and policy services evaluate authorization.
4. Model Router selects an eligible cloud provider.
5. Provider adapter translates the request.
6. Remote provider executes inference.
7. Gateway normalizes the response.
8. Tool Broker evaluates any requested operation.
9. Authorized operations are executed through isolated system services.
10. Context and audit services process the result.
11. The application receives the response.

## 6. RDK Aurora Visual Identity

### 6.1 Official Color Tokens

| Token | Hex |
|---|---|
| aurora-bg | #0B1220 |
| aurora-surface | #14243A |
| aurora-elevated | #1B2D43 |
| aurora-primary | #61D9E8 |
| aurora-ai | #A99BFF |
| aurora-text | #F3F7FC |
| aurora-muted | #AAB8CA |
| aurora-success | #37C99A |
| aurora-warning | #F2B866 |
| aurora-error | #F07178 |

### 6.2 Visual Principles

- Dark-first design.
- Complete light theme.
- Premium and minimal interface.
- Layered surfaces.
- Moderate rounded corners.
- Subtle borders.
- Restrained animations.
- Consistent vector icons.
- Responsive layouts.
- Keyboard-first navigation.

### 6.3 Typography

- Inter or equivalent for interface typography.
- JetBrains Mono for terminal and technical output.

### 6.4 Desktop Components

- rdk-compositor
- rdk-shell
- rdk-launcher
- rdk-dock
- rdk-panel
- rdk-control-center
- rdk-settings
- rdk-window-manager
- rdk-theme-engine
- rdk-ui-kit
- rdk-ai-desktop

The final graphics backend and rendering technology remain subject to a dedicated technical evaluation.

## 7. Security and Cryptography

RDK Crypto is an independent subsystem.

Initial cryptographic design:
- ML-KEM-768
- ML-DSA-65
- X25519 for hybrid key establishment
- HKDF-SHA-384
- AES-256-GCM
- SHA-384 and SHA-3 family

The kernel must not implement heavyweight cryptographic application logic in its critical path.

Cryptographic operations should be provided through isolated userspace services.

External provider TLS security depends on actual endpoint support and interoperable protocols. Internal PQC architecture does not imply that every external connection is post-quantum.

## 8. Official Development Roadmap

- M001: RDK Crypto Foundation
- M002: Crypto Service and IPC
- M003: Trust Root and Boot Verification
- M004: Hybrid Network Security
- M005: Secure Storage
- M006: Signed System Updates
- M007: AI Core and AI Gateway
- M008: OpenAI and Anthropic Providers
- M009: AI Security, Policy and Tool Broker
- M010: MCP and Plugin System
- M011: RDK Server Edition
- M012: Graphics Foundation and Compositor
- M013: RDK Aurora Desktop
- M014: RDK Assistant
- M015: System Integration and Security Audit

## 9. Architectural Principles

1. Rust-first implementation.
2. Microkernel architecture.
3. Isolated userspace services.
4. Capability-based security.
5. Provider-independent AI contracts.
6. Cloud-first AI policy.
7. No mandatory local inference runtime.
8. No vendor lock-in.
9. PQC-oriented trust architecture.
10. Independent graphical environment.
11. Shared Server and Desktop foundations.
12. No unrestricted AI access to privileged system operations.

**Official product direction:** RDK OS is a cloud-first AI-native operating system with an independent Rust architecture, post-quantum security foundations and the RDK Aurora visual identity.