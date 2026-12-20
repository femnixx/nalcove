#include "app/shell.h"
#include <spdlog/spdlog.h>

int main(int argc, char** argv) {
    (void)argc; (void)argv;
    spdlog::set_level(spdlog::level::info);
    spdlog::info("starting notch C++ shell");

    notch::shell::Shell shell;
    if (!shell.initialize()) {
        spdlog::error("shell initialization failed");
        return 1;
    }
    shell.run();
    return 0;
}
