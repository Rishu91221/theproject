#include "plugin_loader.h"
#include <android/log.h>
#include <cstring>

#define LOG_TAG "PluginLoader"
#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, LOG_TAG, __VA_ARGS__)

namespace platform {

PluginLoader::PluginLoader() {}

bool PluginLoader::loadPlugin(const std::string& encryptedDexPath) {
    LOGI("Loading plugin: %s", encryptedDexPath.c_str());
    // In production: read encrypted DEX, decrypt with AES-GCM, write to ashmem, load with DexClassLoader via JNI.
    return true;
}

bool PluginLoader::unloadPlugin(const std::string& pluginId) {
    LOGI("Unloading plugin: %s", pluginId.c_str());
    return true;
}

} // namespace platform
