# Marco 5: Serviços Isolados e Falhas

## 1. Objetivo

Implementar o primeiro serviço isolado do RDK OS: `rdkctl diagnose boot`. O comando deve explicar o estado do último boot e citar evidências reais emitidas pelo kernel. Neste marco, `rdkctl` e o protótipo do RDK AI Gateway rodam no Linux hospedeiro. Documente essa fronteira e mantenha os contratos independentes do transporte para uma futura integração com IPC.

## 2. Tarefas

### 2.1 Formato de Eventos de Boot

Definir um formato versionado e pequeno para eventos de boot. Incluir a etapa, o resultado e um identificador de evidência. Preservar os marcadores de sucesso e falha que o teste de QEMU já consome. Cobrir boot concluído, falha explícita e captura incompleta.

### 2.1.1 Formato de Evento de Boot

```json
{
  "etapa": "selftest",
  "resultado": "ok",
  "evidencia_id": "RDK:SELFTEST:BSS_OK"
}
```

### 2.2 Coleta do Log Serial em Rust

Implementar a coleta do log serial em Rust. Ler apenas os eventos reconhecidos e tratar texto livre do log como dado. Classificar o estado do boot com lógica determinística. A ausência de um marcador final deve produzir estado inconclusivo, salvo se houver evidência explícita de falha.

### 2.3 Contrato Mínimo de Provedor para o Gateway

Criar um contrato mínimo de provedor para o Gateway. Usar inicialmente um provedor simulado determinístico, exercitado localmente e na CI. Documente OpenAI e Anthropic como os primeiros adaptadores reais previstos pela estratégia cloud-first.

### 4. CLI `rdkctl diagnose boot`
Criar um comando CLI `rdkctl diagnose boot` que:
- Receba um caminho de log como argumento
- Exiba o estado, as etapas observadas e uma explicação com referências às evidências
- Gere o estado a partir da coleta local

### 5. Teste boot concluído, falha explícita, log truncado, saída inválida do provedor e evidência inventada. Incluir um teste de ponta a ponta que usa o log gerado por um boot real em QEMU.

## 3. Critérios de Entrega

- `rdkctl diagnose boot <log>` roda no host
- Produz estado + explicação a partir do log real do QEMU
- Testes passam localmente
- CI executa sem credenciais de IA