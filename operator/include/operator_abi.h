/* Mobile stub of the Layer 2 plugin.
 * The desktop build does not use this file. mojo_shared_library exports
 * handshake from operator/mobile_plugin.mojo.
 * This stub returns 0. The core's probe expects 2, so a linked stub fails
 * the plugin handshake and Layer 1 routes the job through the bridge.
 */
#ifndef CORE_BUILD_OPERATOR_ABI_H
#define CORE_BUILD_OPERATOR_ABI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

int64_t core_build_plugin_handshake(void);

#ifdef __cplusplus
}
#endif

#endif
