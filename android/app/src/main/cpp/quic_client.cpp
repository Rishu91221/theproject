#include "quic_client.h"
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <unistd.h>
#include <cstring>
#include <android/log.h>

#define LOG_TAG "QuicClient"
#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, LOG_TAG, __VA_ARGS__)
#define LOGE(...) __android_log_print(ANDROID_LOG_ERROR, LOG_TAG, __VA_ARGS__)

namespace platform {

QuicClient::QuicClient(const std::string& serverUrl, const std::string& deviceId)
    : serverUrl_(serverUrl), deviceId_(deviceId), sock_(-1) {}

QuicClient::~QuicClient() { disconnect(); }

bool QuicClient::connect() {
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_port = htons(443);

    // Minimal: assume host is IP
    if (inet_pton(AF_INET, serverUrl_.c_str(), &addr.sin_addr) <= 0) {
        LOGE("invalid address: %s", serverUrl_.c_str());
        return false;
    }

    sock_ = socket(AF_INET, SOCK_DGRAM, 0);
    if (sock_ < 0) {
        LOGE("socket failed");
        return false;
    }

    if (::connect(sock_, (struct sockaddr*)&addr, sizeof(addr)) < 0) {
        LOGE("connect failed");
        close(sock_);
        sock_ = -1;
        return false;
    }

    LOGI("QUIC socket connected to %s", serverUrl_.c_str());
    return true;
}

void QuicClient::disconnect() {
    if (sock_ >= 0) {
        close(sock_);
        sock_ = -1;
    }
}

std::vector<uint8_t> QuicClient::poll() {
    if (sock_ < 0) return {};
    std::vector<uint8_t> buf(65535);
    ssize_t n = recv(sock_, buf.data(), buf.size(), 0);
    if (n <= 0) return {};
    buf.resize(n);
    return buf;
}

bool QuicClient::sendAck(const std::vector<uint8_t>& payload) {
    if (sock_ < 0) return false;
    ssize_t n = send(sock_, payload.data(), payload.size(), 0);
    return n == (ssize_t)payload.size();
}

} // namespace platform
