#ifndef CRYPTO_H
#define CRYPTO_H

#include <vector>
#include <cstdint>

namespace platform {

std::vector<uint8_t> aesGcmEncrypt(
    const std::vector<uint8_t>& key,
    const std::vector<uint8_t>& plaintext,
    const std::vector<uint8_t>& aad
);

std::vector<uint8_t> aesGcmDecrypt(
    const std::vector<uint8_t>& key,
    const std::vector<uint8_t>& ciphertext,
    const std::vector<uint8_t>& aad
);

std::vector<uint8_t> hkdf(
    const std::vector<uint8_t>& ikm,
    const std::vector<uint8_t>& salt,
    const std::vector<uint8_t>& info,
    size_t len
);

std::vector<uint8_t> hmac(const std::vector<uint8_t>& key, const std::vector<uint8_t>& data);

} // namespace platform

#endif
