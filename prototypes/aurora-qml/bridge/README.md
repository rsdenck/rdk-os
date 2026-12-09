# Bridge (QML <-> Rust)

Estado e validação ficam em Rust (`aurora-core`). A ponte expõe comandos tipados JSON.

## Contrato atual (validado no host)
- Entrada: `UiCommand` JSON (ex: `{"FocusDockItem":"launcher"}`, `"CheckServices"`, `{"AutonomousEvent":"Wake"}`)
- Saída: `{"effect":"...","state":{...}}`
- Fluxo completo demo: `apply(CheckServices)` -> fonte DEMO (`service.status` real pendente no guest) -> estado `Ok`.

## Integração Qt (próximo)
- Camada C++ mínima (`QObject`) chama ABI C de `aurora-core` e expõe propriedades/sinais Qt.
- QML consome propriedades; nenhuma regra de autorização no QML.
