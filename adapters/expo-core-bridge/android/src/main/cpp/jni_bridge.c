#include <jni.h>
#include <stdint.h>

/* Linked against the kernel cdylib and the synthetic operator.
 * core_mcp_dispatch is the outer door. Handshake stays int64_t.
 */
char *core_mcp_dispatch(const char *capability, const char *jsonrpc);
void core_mcp_free_string(char *ptr);
int64_t core_build_plugin_handshake(void);
void core_build_update_device_pressure(uint8_t thermal_level, uint32_t available_mb);

JNIEXPORT jstring JNICALL
Java_expo_modules_corebuild_CoreBuildBridgeModule_nativeMcpDispatch(
    JNIEnv *env, jobject thiz, jstring boot_token, jstring json_rpc) {
    (void)thiz;
    const char *token_c = (*env)->GetStringUTFChars(env, boot_token, NULL);
    const char *rpc_c = (*env)->GetStringUTFChars(env, json_rpc, NULL);
    char *resp_c = core_mcp_dispatch(token_c, rpc_c);
    (*env)->ReleaseStringUTFChars(env, boot_token, token_c);
    (*env)->ReleaseStringUTFChars(env, json_rpc, rpc_c);
    if (resp_c == NULL) {
        return (*env)->NewStringUTF(
            env,
            "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32603,\"message\":\"null FFI pointer\"},\"id\":null}");
    }
    jstring result = (*env)->NewStringUTF(env, resp_c);
    core_mcp_free_string(resp_c);
    return result;
}

JNIEXPORT jlong JNICALL
Java_expo_modules_corebuild_CoreBuildBridgeModule_nativePluginHandshake(
    JNIEnv *env, jobject thiz) {
    (void)env;
    (void)thiz;
    return (jlong)core_build_plugin_handshake();
}

JNIEXPORT void JNICALL
Java_expo_modules_corebuild_CoreBuildBridgeModule_nativeUpdateDevicePressure(
    JNIEnv *env, jobject thiz, jint thermal_level, jint available_mb) {
    (void)env;
    (void)thiz;
    core_build_update_device_pressure((uint8_t)thermal_level, (uint32_t)available_mb);
}
