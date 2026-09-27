#ifndef CANSIM_H0_COMMAND_H
#define CANSIM_H0_COMMAND_H

typedef enum {
    H0_CONSOLE_COMMAND_INVALID = 0,
    H0_CONSOLE_COMMAND_START_THREE,
} h0_console_command_t;

/**
 * H0 intentionally exposes one human command only. Optional terminal CR/LF
 * endings are accepted; arbitrary frame injection is not.
 */
h0_console_command_t h0_parse_console_command(const char *line);

#endif
