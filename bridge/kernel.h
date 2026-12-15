/* Layer 3. JSON-over-FFI. Layer 6 includes this header.
 * Layer 6 does not link Mojo. The core does not grant through this boundary.
 */
#ifndef SIX_LAYER_KERNEL_H
#define SIX_LAYER_KERNEL_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct Kernel Kernel;

Kernel *kernel_boot(const uint8_t *seed, size_t seed_len);
char *kernel_dispatch(Kernel *kernel, const char *envelope_json);
char *kernel_state_hash(const Kernel *kernel);
void kernel_string_free(char *ptr);
void kernel_free(Kernel *kernel);

#ifdef __cplusplus
}
#endif

#endif
