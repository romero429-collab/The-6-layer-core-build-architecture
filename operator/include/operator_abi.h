/* Layer 2 C ABI.
 * core_build_plugin_handshake:
 *   2  native Mojo (Linux, macOS, server)
 *   1  synthetic mobile operator (iOS, Android)
 *   0  stub. Layer 1 routes the job through the bridge.
 * The device probe is a separate check: dot([1, 1], [1, 1]) = 2.
 * core_build_mojo_execute returns a candidate. Layer 1 commits it only
 * when the integer matches the product Layer 1 recomputes.
 * On iOS, a static archive of these symbols needs -force_load. Xcode
 * strips archives that Swift does not reference by name.
 */
#ifndef CORE_BUILD_OPERATOR_ABI_H
#define CORE_BUILD_OPERATOR_ABI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define CORE_BUILD_HANDSHAKE_STUB 0
#define CORE_BUILD_HANDSHAKE_SYNTHETIC 1
#define CORE_BUILD_HANDSHAKE_MOJO 2

int64_t core_build_plugin_handshake(void);

/* thermal_level: 0 nominal, 1 fair, 2 serious, 3 critical.
 * available_mb is what the OS reports as free. The synthetic operator
 * shrinks its ceiling from this. The stub ignores it.
 */
void core_build_update_device_pressure(uint8_t thermal_level, uint32_t available_mb);

int32_t core_build_mojo_execute(
    const char *kernel_op,
    const char *input_json,
    char *output_buf,
    size_t output_buf_len);

#ifdef __cplusplus
}
#endif

#endif
