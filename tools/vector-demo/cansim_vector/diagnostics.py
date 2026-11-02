"""Authored, shareable error fields; never interpolate imported/vendor text."""

import logging
from contextlib import contextmanager


class DiagnosticError(ValueError):
    def __init__(self, code, stage, message, next_step, **facts):
        super().__init__(message)
        self.fields = {
            "code": code,
            "stage": stage,
            "error": message,
            "next_step": next_step,
            **facts,
        }


@contextmanager
def private_library_logs(*names):
    """Pinned library loggers may interpolate paths/names before raising.

    Count diagnostics without retaining private text. Restore filters on every
    exit; do not disable application/root logging or edit vendor global APIs.
    """

    class CountOnly(logging.Filter):
        count = 0

        def filter(self, record):
            if record.levelno >= logging.WARNING:
                self.count += 1
            return False

    counter = CountOnly()
    loggers = [logging.getLogger(name) for name in names]
    for logger in loggers:
        logger.addFilter(counter)
    try:
        yield counter
    finally:
        for logger in loggers:
            logger.removeFilter(counter)
