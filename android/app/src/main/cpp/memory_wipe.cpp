#include "memory_wipe.h"

namespace platform {

void secureWipe(void* ptr, size_t len) {
    volatile uint8_t* p = (volatile uint8_t*)ptr;
    for (size_t i = 0; i < len; i++) {
        p[i] = 0;
    }
}

} // namespace platform
