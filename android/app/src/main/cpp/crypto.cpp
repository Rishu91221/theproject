#include "crypto.h"
#include <openssl/evp.h>
#include <openssl/rand.h>
#include <openssl/hmac.h>
#include <cstring>

namespace platform {

std::vector<uint8_t> aesGcmEncrypt(
    const std::vector<uint8_t>& key,
    const std::vector<uint8_t>& plaintext,
    const std::vector<uint8_t>& aad
) {
    std::vector<uint8_t> nonce(12);
    RAND_bytes(nonce.data(), 12);

    EVP_CIPHER_CTX* ctx = EVP_CIPHER_CTX_new();
    EVP_EncryptInit_ex(ctx, EVP_aes_256_gcm(), nullptr, key.data(), nonce.data());

    if (!aad.empty()) {
        int outLen;
        EVP_EncryptUpdate(ctx, nullptr, &outLen, aad.data(), aad.size());
    }

    std::vector<uint8_t> ciphertext(plaintext.size() + 16);
    int len = 0;
    EVP_EncryptUpdate(ctx, ciphertext.data(), &len, plaintext.data(), plaintext.size());
    int finalLen = 0;
    EVP_EncryptFinal_ex(ctx, ciphertext.data() + len, &finalLen);

    uint8_t tag[16];
    EVP_CIPHER_CTX_ctrl(ctx, EVP_CTRL_GCM_GET_TAG, 16, tag);

    EVP_CIPHER_CTX_free(ctx);

    std::vector<uint8_t> result;
    result.insert(result.end(), nonce.begin(), nonce.end());
    result.insert(result.end(), ciphertext.begin(), ciphertext.begin() + len + finalLen);
    result.insert(result.end(), tag, tag + 16);
    return result;
}

std::vector<uint8_t> aesGcmDecrypt(
    const std::vector<uint8_t>& key,
    const std::vector<uint8_t>& ciphertext,
    const std::vector<uint8_t>& aad
) {
    if (ciphertext.size() < 12 + 16) return {};
    std::vector<uint8_t> nonce(ciphertext.begin(), ciphertext.begin() + 12);
    std::vector<uint8_t> body(ciphertext.begin() + 12, ciphertext.end() - 16);
    std::vector<uint8_t> tag(ciphertext.end() - 16, ciphertext.end());

    EVP_CIPHER_CTX* ctx = EVP_CIPHER_CTX_new();
    EVP_DecryptInit_ex(ctx, EVP_aes_256_gcm(), nullptr, key.data(), nonce.data());

    if (!aad.empty()) {
        int outLen;
        EVP_DecryptUpdate(ctx, nullptr, &outLen, aad.data(), aad.size());
    }

    std::vector<uint8_t> plaintext(body.size());
    int len = 0;
    EVP_DecryptUpdate(ctx, plaintext.data(), &len, body.data(), body.size());

    EVP_CIPHER_CTX_ctrl(ctx, EVP_CTRL_GCM_SET_TAG, 16, tag.data());

    int finalLen = 0;
    int ok = EVP_DecryptFinal_ex(ctx, plaintext.data() + len, &finalLen);
    EVP_CIPHER_CTX_free(ctx);

    if (ok <= 0) return {};
    plaintext.resize(len + finalLen);
    return plaintext;
}

std::vector<uint8_t> hkdf(
    const std::vector<uint8_t>& ikm,
    const std::vector<uint8_t>& salt,
    const std::vector<uint8_t>& info,
    size_t len
) {
    std::vector<uint8_t> out(len);
    EVP_PKEY_CTX* ctx = EVP_PKEY_CTX_new_id(EVP_PKEY_HKDF, nullptr);
    EVP_PKEY_derive_init(ctx);
    EVP_PKEY_CTX_set_hkdf_md(ctx, EVP_sha256());
    EVP_PKEY_CTX_set1_hkdf_salt(ctx, salt.data(), salt.size());
    EVP_PKEY_CTX_set1_hkdf_key(ctx, ikm.data(), ikm.size());
    EVP_PKEY_CTX_add1_hkdf_info(ctx, info.data(), info.size());

    size_t outLen = len;
    EVP_PKEY_derive(ctx, out.data(), &outLen);
    EVP_PKEY_CTX_free(ctx);
    out.resize(outLen);
    return out;
}

std::vector<uint8_t> hmac(const std::vector<uint8_t>& key, const std::vector<uint8_t>& data) {
    unsigned int len = 32;
    std::vector<uint8_t> out(len);
    HMAC(EVP_sha256(), key.data(), key.size(), data.data(), data.size(), out.data(), &len);
    out.resize(len);
    return out;
}

} // namespace platform
