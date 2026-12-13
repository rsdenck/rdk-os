# Preflight Proxmox, 2026-12-13

PoC somente leitura executada no host Proxmox real. Reprodução:
`python3 scripts/pve-preflight.py --output /tmp/rdk-pve-preflight.json`.
Comandos: `qm help create`, `pveversion`; sem alterações de VM.
[Resultado preservado](pve-preflight.json), incluindo hash do kernel examinado.

O gerenciador informou x86_64/aarch64, enquanto o contrato atual da imagem é
RV64. Resultado esperado e observado: blocked_architecture. Não comprova boot,
I/O ou equivalência de desempenho em VM Proxmox.

Caminhos: VM dedicada com QEMU RV64 interno (emulação aninhada explicitamente
identificada), ou port x86-64 seguido de boot nativo da VM gerenciada. O script
falha se não puder consultar/interpretar a arquitetura; nunca presume sucesso.
O alvo RV64 é declarado pelo contrato atual de build, não inferido do raw.
Não fecha o issue #15 nem M006. Não há dependência de credenciais externas.
