"""Software-only two-endpoint transport acceptance, not an ECU simulator."""

import uuid

from can import Message
from can.interfaces.virtual import VirtualBus

from .model import Frame


def exchange(frame):
    channel = "cansim-rehearsal-" + uuid.uuid4().hex
    with (
        VirtualBus(channel=channel, rx_queue_size=8) as tx,
        VirtualBus(channel=channel, rx_queue_size=8) as rx,
    ):
        tx.send(
            Message(
                arbitration_id=frame.identifier,
                is_extended_id=frame.extended,
                is_fd=frame.fd,
                bitrate_switch=frame.brs,
                data=frame.data,
                check=True,
            ),
            timeout=0,
        )
        message = rx.recv(timeout=0.1)
        if message is None:
            raise ValueError("virtual frame was not delivered")
        return Frame(
            message.arbitration_id,
            message.is_extended_id,
            message.is_fd,
            message.bitrate_switch,
            bytes(message.data),
        )
