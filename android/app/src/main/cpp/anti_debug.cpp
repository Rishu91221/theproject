#include "anti_debug.h"
#include <sys/ptrace.h>
#include <unistd.h>
#include <fstream>
#include <string>

namespace platform {

bool AntiDebug::isDebugged() {
    if (ptrace(PTRACE_TRACEME, 0, 0, 0) == -1) {
        return true;
    }

    std::ifstream status("/proc/self/status");
    std::string line;
    while (std::getline(status, line)) {
        if (line.find("TracerPid:") != std::string::npos) {
            int pid = std::stoi(line.substr(10));
            if (pid != 0) return true;
        }
    }

    return false;
}

} // namespace platform
