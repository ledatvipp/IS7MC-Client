#include <jni.h>
#include <stdint.h>
#include <stdlib.h>

extern uint32_t is7mc_core_schema_version(void);
extern char *is7mc_core_dispatch_json(const char *input_ptr);
extern void is7mc_core_free_string(char *ptr);

JNIEXPORT jint JNICALL
Java_net_is7mc_ldclient_CoreBridge_nativeSchemaVersion(JNIEnv *env, jobject thiz) {
    (void)env;
    (void)thiz;
    return (jint)is7mc_core_schema_version();
}

JNIEXPORT jstring JNICALL
Java_net_is7mc_ldclient_CoreBridge_nativeDispatchJson(
    JNIEnv *env,
    jobject thiz,
    jstring request_json
) {
    (void)thiz;
    if (request_json == NULL) {
        return (*env)->NewStringUTF(
            env,
            "{\"ok\":false,\"error\":{\"code\":\"Unknown\",\"message_key\":\"error.null_input\",\"recoverable\":false}}"
        );
    }

    const char *utf8_req = (*env)->GetStringUTFChars(env, request_json, NULL);
    if (utf8_req == NULL) {
        return (*env)->NewStringUTF(
            env,
            "{\"ok\":false,\"error\":{\"code\":\"Unknown\",\"message_key\":\"error.oom\",\"recoverable\":false}}"
        );
    }

    char *rust_resp = is7mc_core_dispatch_json(utf8_req);
    (*env)->ReleaseStringUTFChars(env, request_json, utf8_req);

    if (rust_resp == NULL) {
        return (*env)->NewStringUTF(
            env,
            "{\"ok\":false,\"error\":{\"code\":\"Unknown\",\"message_key\":\"error.null_response\",\"recoverable\":false}}"
        );
    }

    jstring java_resp = (*env)->NewStringUTF(env, rust_resp);
    is7mc_core_free_string(rust_resp);
    return java_resp;
}
