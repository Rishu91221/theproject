#include "ratchet.h"
#include "crypto.h"
#include <cstring>

namespace platform {

RatchetState::RatchetState() {
    rootKey.assign(32, 0);
    sendChain.assign(32, 0);
    recvChain.assign(32, 0);
}

RatchetState::RatchetState(
    const std::vector<uint8_t>& root,
    const std::vector<uint8_t>& send,
    const std::vector<uint8_t>& recv
) : rootKey(root), sendChain(send), recvChain(recv) {}

std::vector<uint8_t> RatchetState::nextSendKey() {
    auto result = hmac(sendChain, {0x01});
    sendChain = hmac(sendChain, {0x02});
    sendSeq++;
    return hkdf(result, std::vector<uint8_t>(32, 0), std::vector<uint8_t>{'m','s','g'}, 32);
}

std::vector<uint8_t> RatchetState::nextRecvKey() {
    auto result = hmac(recvChain, {0x01});
    recvChain = hmac(recvChain, {0x02});
    recvSeq++;
    return hkdf(result, std::vector<uint8_t>(32, 0), std::vector<uint8_t>{'m','s','g'}, 32);
}

std::vector<uint8_t> RatchetState::encrypt(const std::vector<uint8_t>& plaintext, const std::vector<uint8_t>& aad) {
    auto key = nextSendKey();
    return aesGcmEncrypt(key, plaintext, aad);
}

std::vector<uint8_t> RatchetState::decrypt(const std::vector<uint8_t>& ciphertext, const std::vector<uint8_t>& aad) {
    auto key = nextRecvKey();
    return aesGcmDecrypt(key, ciphertext, aad);
}

} // namespace platform
