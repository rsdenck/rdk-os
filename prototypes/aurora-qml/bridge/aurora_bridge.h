/* Aurora Bridge (C ABI) - integração mínima para camada Qt/C++.
 * A lógica permanece em Rust (aurora-core). C++ apenas adapta sinais/slots Qt.
 */
#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef void* AuroraCoreHandle;
AuroraCoreHandle aurora_core_new(void);
void aurora_core_free(AuroraCoreHandle handle);
/* cmd_json / out_json: UTF-8 JSON. out_json deve ser liberado por aurora_string_free. */
int aurora_core_apply_json(AuroraCoreHandle handle, const char* cmd_json, char** out_json);
int aurora_core_check_services(AuroraCoreHandle handle, char** out_json);
int aurora_core_refresh_kernel_status(AuroraCoreHandle handle, char** out_json);
void aurora_string_free(char* s);

#ifdef __cplusplus
}
#endif
