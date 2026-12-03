#include <jni.h>
#include "crypto.h"
#include <vector>

using namespace platform;

static std::vector<uint8_t> toVector(JNIEnv* env, jbyteArray arr) {
    jsize len = env->GetArrayLength(arr);
    std::vector<uint8_t> out(len);
    env->GetByteArrayRegion(arr, 0, len, reinterpret_cast<jbyte*>(out.data()));
    return out;
}

static jbyteArray toJByteArray(JNIEnv* env, const std::vector<uint8_t>& v) {
    jbyteArray arr = env->NewByteArray(v.size());
    env->SetByteArrayRegion(arr, 0, v.size(), reinterpret_cast<const jbyte*>(v.data()));
    return arr;
}

extern "C" {

JNIEXPORT jbyteArray JNICALL
Java_com_platform_client_core_CryptoLayer_nativeHkdf(
    JNIEnv* env, jobject, jbyteArray ikm, jbyteArray salt, jbyteArray info, jint len
) {
    auto out = hkdf(toVector(env, ikm), toVector(env, salt), toVector(env, info), len);
    return toJByteArray(env, out);
}

JNIEXPORT jbyteArray JNICALL
Java_com_platform_client_core_CryptoLayer_nativeHmac(
    JNIEnv* env, jobject, jbyteArray key, jbyteArray data
) {
    auto out = hmac(toVector(env, key), toVector(env, data));
    return toJByteArray(env, out);
}

JNIEXPORT jbyteArray JNICALL
Java_com_platform_client_core_CryptoLayer_nativeAesGcmEncrypt(
    JNIEnv* env, jobject, jbyteArray key, jbyteArray plaintext, jbyteArray aad
) {
    auto out = aesGcmEncrypt(toVector(env, key), toVector(env, plaintext), toVector(env, aad));
    return toJByteArray(env, out);
}

JNIEXPORT jbyteArray JNICALL
Java_com_platform_client_core_CryptoLayer_nativeAesGcmDecrypt(
    JNIEnv* env, jobject, jbyteArray key, jbyteArray ciphertext, jbyteArray aad
) {
    auto out = aesGcmDecrypt(toVector(env, key), toVector(env, ciphertext), toVector(env, aad));
    return toJByteArray(env, out);
}

}
