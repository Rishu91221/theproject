#ifndef RATCHET_H
#define RATCHET_H

#include <vector>
#include <cstdint>

namespace platform {

class RatchetState {
public:
    RatchetState();
    RatchetState(
        const std::vector<uint8_t>& root,
        const std::vector<uint8_t>& send,
        const std::vector<uint8_t>& recv
    );

    std::vector<uint8_t> nextSendKey();
    std::vector<uint8_t> nextRecvKey();

    std::vector<uint8_t> encrypt(const std::vector<uint8_t>& plaintext, const std::vector<uint8_t>& aad);
    std::vector<uint8_t> decrypt(const std::vector<uint8_t>& ciphertext, const std::vector<uint8_t>& aad);

private:
    std::vector<uint8_t> rootKey;
    std::vector<uint8_t> sendChain;
    std::vector<uint8_t> recvChain;
    uint32_t sendSeq = 0;
    uint32_t recvSeq = 0;
};

} // namespace platform

#endif
