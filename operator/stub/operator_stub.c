#include "operator_abi.h"

int64_t core_build_plugin_handshake(void) {
    return CORE_BUILD_HANDSHAKE_STUB;
}

void core_build_update_device_pressure(uint8_t thermal_level, uint32_t available_mb) {
    (void)thermal_level;
    (void)available_mb;
}

int32_t core_build_mojo_execute(
    const char *kernel_op,
    const char *input_json,
    char *output_buf,
    size_t output_buf_len) {
    (void)kernel_op;
    (void)input_json;
    (void)output_buf;
    (void)output_buf_len;
    return -1;
}
