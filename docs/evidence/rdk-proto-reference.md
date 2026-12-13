# RDK PROTO: revisão da referência externa

Repositório: https://github.com/rsdenck/rdk-proto
Revisão: 3b78d7591f6086cddac4b7ac25c5545e19dc1ae6, branch master.
Data: 2026-12-13. Ambiente: host Linux amd64; teste com Go 1.24.0.

O Go instalado era 1.23.5 e recusou go.mod, que exige 1.24. Uma toolchain
1.24.0 foi baixada somente no cache temporário, sem substituir o Go do host.

Reprodução em cópia dessa revisão:

```bash
GOTOOLCHAIN=go1.24.0 GOCACHE=/tmp/rdk-proto-go-cache GOMODCACHE=/tmp/rdk-proto-go-modcache go test ./...
```

Resultado global: FAIL, saída 1. Dois programas importam rsproto/rsstore,
pacote ausente: rsstore_compact_test e rsstore_testdebug. O pacote store existe,
mas não foi alterado ou usado como substituto automático nesta revisão.
Os testes dos pacotes de protocolo, transporte, SDK, identidade e outros
reportaram sucesso conforme [log integral](rdk-proto-reference/tests.log).
Nenhum arquivo do remoto foi modificado e nenhum teste Go foi chamado de
prova nativa RDK OS. Sucesso de testes não é auditoria criptográfica.

O README e docs/transport.md/security-notes.md foram lidos na referência:
projeto experimental, primitivas próprias sem auditoria e autenticação de
identidade exigida acima do link efêmero. Essas limitações entram no plano
RDK_PROTO.md. Não houve tráfego entre dois guests RDK OS nesta entrega.
