#include "h0/command.h"

#include <stddef.h>

h0_console_command_t h0_parse_console_command(const char *line) {
    static const char expected[] = "start 3";

    if (line == NULL) {
        return H0_CONSOLE_COMMAND_INVALID;
    }

    size_t index = 0;
    while (expected[index] != '\0') {
        if (line[index] != expected[index]) {
            return H0_CONSOLE_COMMAND_INVALID;
        }
        ++index;
    }

    if (line[index] == '\r') {
        ++index;
    }
    if (line[index] == '\n') {
        ++index;
    }

    return line[index] == '\0' ? H0_CONSOLE_COMMAND_START_THREE
                                : H0_CONSOLE_COMMAND_INVALID;
}
