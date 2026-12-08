# RDK OS - Projeto de Desenvolvimento

## 1. Visão Geral

O RDK OS é um sistema operacional independente com microkernel próprio em Rust.
O objetivo é entregar um binário RV64 que inicializa em QEMU virt, escreve na UART
e tem um teste de boot automatizado.

## 2. Marcos de Implementação

### Marco 1: Boot Verificável (EM ANDAMENTO)
- Criar workspace Cargo e fixar versão do Rust e alvo bare metal RV64.
- Registrar escolha do firmware, modo de privilégio e endereço de carregamento.
- Implementar entrada de boot, pilha inicial, layout de memória no linker e inicialização para entrar no Rust no_std.
- Inicializar a UART e executar um autoteste que confirme zeramento da BSS e escrita/leitura de dado mutável.
- Emitir `RDK:BOOT:OK` somente após concluir os autotestes.
- Fornecer comandos simples e documentados para compilar, iniciar o QEMU e testar o boot sem interface gráfica.
- Configurar GitHub Actions para rodar o mesmo teste e anexar o log serial em caso de falha.
- Atualizar o README com os comandos reais e o estado da implementação.

### Marco 2: Processos e Troca de Contexto (EM ANDAMENTO)
- Implementar a primeira função de IA do RDK OS: `rdkctl diagnose boot`.
- O comando deve explicar o estado do último boot e citar evidências reais emitidas pelo kernel.
- rdkctl e o protótipo do RDK AI Gateway rodam no Linux hospedeiro.
- Documentar essa fronteira e manter os contratos independentes do transporte para uma futura integração com IPC.

### Marco 3: Memória e Isolamento (PENDENTE)
- Descobrir a memória e as regiões reservadas a partir dos dados da plataforma.
- Implementar alocação física, paginação Sv39 e espaços de endereçamento por processo.
- Aplicar permissões de leitura, escrita e execução.
- Testar que uma falha de memória em um processo de usuário é contida e que o kernel continua operando.

### Marco 4: Processos, Threads e Syscalls (PENDENTE)
- Carregar o primeiro processo init, entrar no modo usuário e implementar troca de contexto e preempção por timer.
- Definir uma ABI inicial de syscalls com validação de ponteiros e tamanhos vindos do espaço de usuário.
- Provar em QEMU que dois processos progridem e que argumentos inválidos retornam um erro controlado.

## 3. Critérios de Entrega

O escopo deste marco termina no boot verificável. Deixe processos em modo usuário, IPC, rede, interface gráfica e provedores de IA para marcos posteriores. Mantenha o kernel próprio e use Linux apenas como ambiente de desenvolvimento.

O teste de boot deve:
- Ter timeout
- Guardar o log serial
- Falhar se faltar o marcador de sucesso (`RDK:BOOT:OK`)
- Falhar se aparecer um marcador de falha
- Encerrar o QEMU de forma limpa

## 4. Ambiente de Desenvolvimento

- Linux VM no Proxmox VE
- QEMU virt (TCQ para testes em host x86_64)
- Alvo: RISC-V 64 bits
- Modo de privilégio: M-mode
- Endereço de carregamento: 0x80200000
- Firmware: nenhum (carregamento direto pelo QEMU)
- Hart ativo: hart 0 (único)