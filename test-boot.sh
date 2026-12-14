#!/usr/bin/env bash
# test-boot.sh: Teste de boot do RDK OS no QEMU virt (imagem raw ou ELF).
#
# Valida, em ordem:
#   1) boot concluído (RDK:BOOT:OK)
#   2) init em modo usuário executou (RDK:INIT:modo usuario OK)
#   3) init supervisor continua ativo após recuperar serviço
#
# Também falha se houver marcadores de erro/pânico.
# Preserva log serial (boot.log) e stderr/stdout do QEMU.
#
# Uso: ./test-boot.sh [timeout_em_segundos]  (padrão: 30s)
set -euo pipefail

cd "$(dirname "$0")"

QEMU="${QEMU_BIN:-qemu-system-riscv64}"
if ! command -v "$QEMU" >/dev/null 2>&1; then
  for p in /usr/bin/qemu-system-riscv64 /usr/local/bin/qemu-system-riscv64; do
    if [ -x "$p" ]; then QEMU="$p"; break; fi
  done
fi
KERNEL="${KERNEL_BIN:-kernel.bin}"
TIMEOUT="${1:-30}"
LOG_FILE="${LOG_FILE:-boot.log}"
PANIC_MARKER="RDK:BOOT:PANIC"
SELFTEST_FAIL_MARKER="RDK:BOOT:SELFTEST_FAIL"
BOOT_OK_MARKER="RDK:BOOT:OK"
INIT_OK_MARKER="RDK:INIT:modo usuario OK"
INIT_READY_MARKER="RDK:INIT:SUPERVISOR:READY"
TIMER_PREEMPT_MARKER="RDK:M006:TIMER:PREEMPT:OK"
IPC_WAIT_MARKER="RDK:M006:IPC:WAIT:OK"
IPC_WAKE_MARKER="RDK:M006:IPC:WAKE:OK"

if [[ ! -f "$KERNEL" ]]; then
  echo "[test-boot] ERRO: $KERNEL não encontrado. Rode ./build.sh primeiro." >&2
  exit 1
fi

echo "[test-boot] Iniciando teste de boot (timeout: ${TIMEOUT}s)"
echo "[test-boot] Log serial: $LOG_FILE"

rm -f "$LOG_FILE" qemu.stdout.log qemu.stderr.log

"$QEMU" \
  -machine virt \
  -m 256M \
  -smp 1 \
  -cpu rv64 \
  -bios none \
  -kernel "$KERNEL" \
  -nographic \
  -serial file:"$LOG_FILE" \
  >qemu.stdout.log 2>qemu.stderr.log &
QEMU_PID=$!

echo "[test-boot] QEMU iniciado (PID: $QEMU_PID). Aguardando timeout..."

sleep "$TIMEOUT"

if kill -0 "$QEMU_PID" 2>/dev/null; then
  echo "[test-boot] Timeout alcançado. Encerrando QEMU (PID: $QEMU_PID)..."
  kill "$QEMU_PID" 2>/dev/null || true
  sleep 2
  if kill -0 "$QEMU_PID" 2>/dev/null; then
    kill -9 "$QEMU_PID" 2>/dev/null || true
  fi
else
  echo "[test-boot] QEMU encerrou naturalmente antes do timeout."
fi

wait "$QEMU_PID" 2>/dev/null || true

echo "------------------------------------------------------------"
echo "[test-boot] Analisando log serial: $LOG_FILE"

if [[ ! -f "$LOG_FILE" ]]; then
  echo "[test-boot] FALHA: não foi gerado log serial."
  echo "--- qemu.stderr.log ---"
  cat qemu.stderr.log 2>/dev/null || true
  echo "--- qemu.stdout.log ---"
  cat qemu.stdout.log 2>/dev/null || true
  exit 1
fi

# Sanitiza NUL para evitar warnings no bash/grep.
CLEAN_LOG="$(tr -d '\000' < "$LOG_FILE")"

show_logs() {
  echo "--- Conteúdo do log (serial) ---"
  cat "$LOG_FILE" || true
  echo "--- qemu.stderr.log ---"
  cat qemu.stderr.log 2>/dev/null || true
  echo "--- qemu.stdout.log ---"
  cat qemu.stdout.log 2>/dev/null || true
}

# Marcadores de erro (qualquer ocorrência falha)
if printf '%s\n' "$CLEAN_LOG" | grep -Fq "$PANIC_MARKER"; then
  echo "[test-boot] FALHA: marcador de pânico encontrado ($PANIC_MARKER)."
  show_logs
  exit 1
fi
if printf '%s\n' "$CLEAN_LOG" | grep -Fq "$SELFTEST_FAIL_MARKER"; then
  echo "[test-boot] FALHA: marcador de falha de autoteste encontrado ($SELFTEST_FAIL_MARKER)."
  show_logs
  exit 1
fi
if printf '%s\n' "$CLEAN_LOG" | grep -Fq "RDK:TRAP:unexpected"; then
  echo "[test-boot] FALHA: trap inesperado detectado."
  show_logs
  exit 1
fi
if printf '%s\n' "$CLEAN_LOG" | grep -Eq "RDK:M006:.*:FAIL|RDK:M5:.*:FAIL|RDK:IPC:.*:FAIL|RDK:CAP:.*:FAIL|RDK:USER:.*:(FAIL|BAD)|RDK:INIT:EVENT:INVALID|RDK:STORAGE:USER:FAIL"; then
  echo "[test-boot] FALHA: marcador de falha M5/IPC/USER detectado."
  show_logs
  exit 1
fi

# Ordem obrigatória: BOOT_OK -> INIT_OK -> init supervisor READY.
boot_line=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "$BOOT_OK_MARKER" | head -n1 | cut -d: -f1 || true)
init_line=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "$INIT_OK_MARKER" | head -n1 | cut -d: -f1 || true)
init_pid=$(sed -n 's/.*RDK:PROC:init pid=\(0x[0-9a-f]*\).*/\1/p' <<< "$CLEAN_LOG" | head -n1)
init_ready=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "$INIT_READY_MARKER" | head -n1 | cut -d: -f1 || true)
cap_delegate=$(awk '/RDK:INIT:CAP:DELEGATE:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
cap_revoke=$(awk '/RDK:INIT:CAP:REVOKE:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
cap_deny=$(awk '/RDK:INIT:CAP:DENY:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
cap_client_use=$(awk '/RDK:USER:CLI:CAP:USE:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
cap_client_revoked=$(awk '/RDK:USER:CLI:CAP:REVOKED:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
cap_invalid_deny=$(awk '/RDK:INIT:CAP:INVALID:DENY:OK/ {print NR; exit}' <<< "$CLEAN_LOG")

if [[ -z "$boot_line" ]]; then
  echo "[test-boot] FALHA: marcador de boot não encontrado ($BOOT_OK_MARKER)."
  show_logs
  exit 1
fi
if [[ -z "$init_line" ]]; then
  echo "[test-boot] FALHA: marcador de init em modo usuário não encontrado ($INIT_OK_MARKER)."
  show_logs
  exit 1
fi
if [[ -z "$init_pid" || -z "$init_ready" || -z "$cap_delegate" || -z "$cap_revoke" || -z "$cap_deny" || -z "$cap_client_use" || -z "$cap_client_revoked" || -z "$cap_invalid_deny" ]]; then
  echo "[test-boot] FALHA: PID/init supervisor ou prova de delegação/revogação ausente."
  show_logs
  exit 1
fi

if ! (( boot_line < init_line && init_line < cap_invalid_deny && cap_client_use < cap_client_revoked && cap_delegate < cap_revoke && cap_revoke < cap_deny )); then
  echo "[test-boot] FALHA: ordem causal inválida dos marcadores (boot=$boot_line init=$init_line invalid=$cap_invalid_deny client_use=$cap_client_use client_revoked=$cap_client_revoked delegate=$cap_delegate revoke=$cap_revoke deny=$cap_deny ready=$init_ready)."
  show_logs
  exit 1
fi
if grep -Fq "RDK:PROC:exit pid=$init_pid" <<< "$CLEAN_LOG"; then
  echo "[test-boot] FALHA: init supervisor encerrou após a recuperação (pid=$init_pid)."
  show_logs
  exit 1
fi

# M5: marcadores de fluxo real usuário (cliente/serviço)
cli_send=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "RDK:USER:CLI:SEND:OK" | head -n1 | cut -d: -f1 || true)
cli_deny=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "RDK:USER:CLI:DENY:OK" | head -n1 | cut -d: -f1 || true)
cli_supervisor_deny=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "RDK:USER:CLI:SUPERVISOR:DENY:OK" | head -n1 | cut -d: -f1 || true)
svc_recv=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "RDK:USER:SVC:RECV:OK" | head -n1 | cut -d: -f1 || true)
svc_send=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "RDK:USER:SVC:SEND:OK" | head -n1 | cut -d: -f1 || true)
cli_pong=$(printf '%s\n' "$CLEAN_LOG" | grep -nF "RDK:USER:CLI:PONG:OK" | head -n1 | cut -d: -f1 || true)

for name_val in cli_send:$cli_send cli_deny:$cli_deny cli_supervisor_deny:$cli_supervisor_deny svc_recv:$svc_recv svc_send:$svc_send cli_pong:$cli_pong; do
  name="${name_val%%:*}"; val="${name_val#*:}"
  if [[ -z "$val" ]]; then
    echo "[test-boot] FALHA: marcador M5 ausente ($name)."
    show_logs
    exit 1
  fi
done

if ! (( cli_supervisor_deny < cli_send && cli_send < cli_deny && cli_send < svc_recv && svc_recv < svc_send && svc_send < cli_pong )); then
  echo "[test-boot] FALHA: ordem inválida dos marcadores M5 (supervisor-deny=$cli_supervisor_deny send=$cli_send deny=$cli_deny svc_recv=$svc_recv svc_send=$svc_send pong=$cli_pong)."
  show_logs
  exit 1
fi

for marker in RDK:M006:MEM:SV39:RECLAIM:OK RDK:M006:MEM:SLOT_REUSE:OK RDK:M006:MEM:BOOT_PAGES=0x00000050; do
  if ! grep -Fq "$marker" <<< "$CLEAN_LOG"; then
    echo "[test-boot] FALHA: marcador de memória ausente ($marker)"
    show_logs
    exit 1
  fi
done
if ! grep -Fq "RDK:M006:HEAP:EXIT:OK" <<< "$CLEAN_LOG" || ! grep -Fq "RDK:M5:LIFECYCLE:OK" <<< "$CLEAN_LOG"; then
  echo "[test-boot] FALHA: reciclagem de processos e endpoints sem comprovação."
  show_logs
  exit 1
fi
if ! grep -Fq "RDK:M5:IPC:QUEUE:OK" <<< "$CLEAN_LOG"; then
  echo "[test-boot] FALHA: capacidade, contrapressão ou ordem da fila IPC sem comprovação."
  show_logs
  exit 1
fi
if ! grep -Fq "$TIMER_PREEMPT_MARKER" <<< "$CLEAN_LOG"; then
  echo "[test-boot] FALHA: o timer não preemptou a tarefa userspace sem yield."
  show_logs
  exit 1
fi
ipc_wait_line=$(awk -v marker="$IPC_WAIT_MARKER" 'index($0, marker) {print NR; exit}' <<< "$CLEAN_LOG")
ipc_wake_line=$(awk -v marker="$IPC_WAKE_MARKER" 'index($0, marker) {print NR; exit}' <<< "$CLEAN_LOG")
if [[ -z "$ipc_wait_line" || -z "$ipc_wake_line" ]] || ! (( ipc_wait_line < ipc_wake_line )); then
  echo "[test-boot] FALHA: IPC não comprovou o ciclo bloqueio/wake ($ipc_wait_line -> $ipc_wake_line)."
  show_logs
  exit 1
fi

# Each ELF probe checks data, BSS, IPC and heap before its forbidden access.
if ! awk '
  /RDK:M006:ELF:USER:OK/ { ready++ }
  /RDK:PROC:fault/ {
    if ($4 == "addr=0x80780000" && $3 == "cause=0x00000007") rx_write++
    if ($4 == "addr=0x80791000" && $3 == "cause=0x00000007") ro_write++
    if ($4 == "addr=0x807a1000" && $3 == "cause=0x00000001") ro_exec++
    if ($4 == "addr=0x807b2000" && $3 == "cause=0x00000001") rw_exec++
    if ($4 == "addr=0x80000000" && $3 == "cause=0x00000005") kernel_read++
  }
  END { exit !(ready == 5 && rx_write == 1 && ro_write == 1 &&
               ro_exec == 1 && rw_exec == 1 && kernel_read == 1) }
' <<< "${CLEAN_LOG//$'\r'/}"; then
  echo "[test-boot] FALHA: permissões ELF em U-mode sem comprovação."
  show_logs
  exit 1
fi

# The PMP probe is a separate U-mode process. Round-robin scheduling may run it
# before init's first marker, so only require that it follows the boot marker.
pmp_deny=$(awk '/RDK:USER:PMP:SYSCALL_DENY:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
pmp_fault=$(awk '/RDK:PROC:fault pid=0x[0-9a-f]+ cause=0x00000005 addr=0x80400000/ {print NR; exit}' <<< "$CLEAN_LOG")
pmp_store=$(awk '/RDK:PROC:fault pid=0x[0-9a-f]+ cause=0x00000007 addr=0x80710000/ {print NR; exit}' <<< "$CLEAN_LOG")
pmp_exec=$(awk '/RDK:PROC:fault pid=0x[0-9a-f]+ cause=0x00000001 addr=0x8072fffc/ {print NR; exit}' <<< "$CLEAN_LOG")
heap_free_fault=$(awk '/RDK:PROC:fault pid=0x[0-9a-f]+ cause=0x00000005 addr=0x80732000/ {print NR; exit}' <<< "$CLEAN_LOG")
heap_nx_fault=$(awk '/RDK:PROC:fault pid=0x[0-9a-f]+ cause=0x00000001 addr=0x80742000/ {print NR; exit}' <<< "$CLEAN_LOG")
heap_user_ok=$(awk '/RDK:M006:HEAP:U:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
service_restart=$(awk '/RDK:M5:SERVICE:RESTART:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
service_fault=$(awk '/RDK:PROC:fault pid=0x[0-9a-f]+ cause=0x00000005 addr=0x00000000/ {print NR; exit}' <<< "$CLEAN_LOG")
service_backoff=$(awk '/RDK:INIT:SERVICE:BACKOFF:WAIT/ {print NR; exit}' <<< "$CLEAN_LOG")
init_supervised=$(awk '/RDK:INIT:SUPERVISED_RESTART:OK/ {print NR; exit}' <<< "$CLEAN_LOG")
init_ready_line=$(awk '/RDK:INIT:SUPERVISOR:READY/ {print NR; exit}' <<< "$CLEAN_LOG")
service_exhausted=$(awk '/RDK:INIT:SERVICE:RESTARTS_EXHAUSTED/ {print NR; exit}' <<< "$CLEAN_LOG")
service_exhausted_last=$(awk '/RDK:INIT:SERVICE:RESTARTS_EXHAUSTED/ {line=NR} END {print line+0}' <<< "$CLEAN_LOG")
init_ready_after_exhaustion=$(awk '/RDK:INIT:SUPERVISOR:READY/ {line=NR} END {print line+0}' <<< "$CLEAN_LOG")
service_restart_count=$(awk '/RDK:M5:SERVICE:RESTART:OK/ {count++} END {print count+0}' <<< "$CLEAN_LOG")
service_exhausted_count=$(awk '/RDK:INIT:SERVICE:RESTARTS_EXHAUSTED/ {count++} END {print count+0}' <<< "$CLEAN_LOG")
second_attempt_count=$(awk '/RDK:M5:SERVICE:RESTART:OK/ && /attempt=0x0*2([^0-9a-f]|$)/ {count++} END {print count+0}' <<< "$CLEAN_LOG")
supervised_restart_count=$(awk '/RDK:INIT:SUPERVISED_RESTART:OK/ {count++} END {print count+0}' <<< "$CLEAN_LOG")
restart_ids=$(sed -n 's/.*RDK:M5:SERVICE:RESTART:OK old=\(0x[0-9a-f]*\) new=\(0x[0-9a-f]*\) attempt=.*/\1 \2/p' <<< "$CLEAN_LOG" | head -n1)
restart_old_pid="${restart_ids%% *}"
restart_new_pid="${restart_ids#* }"
fault_count=$(awk '/RDK:PROC:fault/ {count++} END {print count+0}' <<< "$CLEAN_LOG")
if [[ -z "$pmp_deny" || -z "$pmp_fault" || -z "$pmp_store" || -z "$pmp_exec" || -z "$heap_free_fault" || -z "$heap_nx_fault" || -z "$heap_user_ok" || -z "$service_fault" || -z "$service_backoff" || -z "$service_restart" || -z "$init_supervised" || -z "$init_ready_line" || -z "$service_exhausted" || -z "$init_ready_after_exhaustion" || -z "$restart_new_pid" || "$restart_old_pid" == "$restart_new_pid" || "$fault_count" != 15 || "$service_restart_count" != 3 || "$second_attempt_count" != 1 || "$supervised_restart_count" != 3 || "$service_exhausted_count" != 2 ]] ||
   ! (( boot_line < pmp_deny && pmp_deny < pmp_fault && pmp_fault < pmp_store && pmp_store < pmp_exec && pmp_exec < service_fault && service_fault < service_restart && service_restart < init_supervised && init_supervised < init_ready_line && cli_supervisor_deny < cli_send && cli_send < cli_deny && cli_deny < cli_pong && svc_recv < svc_send && service_exhausted < service_exhausted_last && service_exhausted_last < init_ready_after_exhaustion )); then
  echo "[test-boot] FALHA: isolamento PMP ou recuperação supervisionada do serviço sem comprovação (faults=$fault_count restarts=$service_restart_count attempt2=$second_attempt_count supervised=$supervised_restart_count exhausted=$service_exhausted_count backoff=$service_backoff)."
  show_logs
  exit 1
fi

echo "[test-boot] SUCESSO: boot, timer preemptivo, IPC bloqueante/wake, capabilities, init supervisor persistente, barreira PMP e recuperação verificados."
echo "--- Conteúdo do log (serial) ---"
cat "$LOG_FILE"
exit 0
