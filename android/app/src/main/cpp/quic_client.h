#ifndef QUIC_CLIENT_H
#define QUIC_CLIENT_H

#include <string>
#include <vector>
#include <cstdint>

namespace platform {

class QuicClient {
public:
    QuicClient(const std::string& serverUrl, const std::string& deviceId);
    ~QuicClient();

    bool connect();
    void disconnect();
    std::vector<uint8_t> poll();
    bool sendAck(const std::vector<uint8_t>& payload);

private:
    std::string serverUrl_;
    std::string deviceId_;
    int sock_;
};

} // namespace platform

#endif
