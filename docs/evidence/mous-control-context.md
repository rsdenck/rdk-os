# MOUS: contrato do plano de controle

Código testado: 42bcc6c. Ambiente: testes Rust no host x86-64.
Reprodução: cargo test --locked -p rdk-ai-core.

Quatro testes da biblioteca e três do executável passaram. O contrato novo
validou manifesto/prompt de controle, autoridade, estado de componentes, origem
do contexto, rejeição de versão/identidade inválida e limite de tamanho.
Strings de contexto foram serializadas como JSON sem executar instruções.
Log preservado em mous-control-context/tests.log.

Esta prova é de biblioteca e fixtures. Não conectou provedor, não realizou
login, não concedeu capabilities nem executou ação nativa. Não constitui
garantia de segurança do modelo por formatação de prompt. Executor, inventário
observado e migração dos prompts legados seguem pendentes, conforme
MOUS_CONTROL_PLANE.md. Credenciais não foram usadas neste teste.
