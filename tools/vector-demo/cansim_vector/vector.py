"""Explicit Windows XL adapter. No DLL import or discovery at module import."""

import os
import time

from .diagnostics import DiagnosticError, private_library_logs
from .model import Frame, Observation, SourceFault, canonical


def _runtime_error():
    return DiagnosticError(
        "vector_runtime_unavailable",
        "runtime",
        "The Vector XL runtime could not be loaded.",
        "Use Windows x64 and the approved Vector driver/XL runtime for VN1640A. Ask IT to check installation and process architecture; this is not evidence that the interface is absent.",
        runtime="unavailable",
        discovery="not_attempted",
        supported_family="unknown",
        physical_readiness="not_checked",
    )


def _load_canlib():
    if os.name != "nt":
        raise DiagnosticError(
            "vector_platform_unsupported",
            "platform",
            "Vector XL access requires Windows.",
            "Use the Windows bundle; offline inspect/preview/rehearse work on this platform.",
            runtime="not_checked",
            discovery="not_attempted",
            supported_family="unknown",
            physical_readiness="not_checked",
        )
    with private_library_logs(
        "can.interfaces.vector.canlib", "can.interfaces.vector.xldriver"
    ):
        try:
            from can.interfaces.vector import canlib
        except Exception:  # noqa: BLE001 -- loader errors can expose local DLL paths
            raise _runtime_error() from None
    return canlib


def _driver():
    canlib = _load_canlib()
    if canlib.xldriver is None:
        raise _runtime_error()
    return canlib.VectorBus, canlib.get_channel_configs, canlib.xldefine


def discovery(include_identity=False):
    """Read configuration only: no port, channel activation or bus construction.

    python-can 4.6.1 get_channel_configs() turns VectorError into []. Use its
    pinned ctypes definitions with explicit error/cleanup handling instead.
    """
    canlib = _load_canlib()
    driver = canlib.xldriver
    if driver is None:
        raise _runtime_error()
    config = canlib.xlclass.XLdriverConfig()
    opened, failure, cleanup = False, None, "not_needed"
    stage = "open_driver"
    try:
        driver.xlOpenDriver()
        opened = True
        stage = "enumerate_channels"
        driver.xlGetDriverConfig(config)
        if not 0 <= config.channelCount <= len(config.channel):
            raise ValueError("invalid channel count")
    except Exception:  # noqa: BLE001 -- report stage, not private driver exception text
        failure = stage
    finally:
        if opened:
            try:
                driver.xlCloseDriver()
                cleanup = "closed"
            except Exception:  # noqa: BLE001 -- a close failure is not a successful check
                cleanup = "failed"
                failure = failure or "close_driver"
    if failure:
        raise DiagnosticError(
            "vector_discovery_failed",
            failure,
            "Vector XL configuration discovery failed.",
            "Check the approved Vector driver/runtime installation with IT. No channel was activated and no transmission was requested.",
            runtime="available",
            discovery="failed",
            supported_family="unknown",
            driver_cleanup=cleanup,
            physical_readiness="not_checked",
        )
    channels = list(config.channel[: config.channelCount])
    xl = canlib.xldefine
    supported = [c for c in channels if c.hwType == xl.XL_HardwareType.XL_HWTYPE_VN1640]
    report = {
        "schema": 1,
        "state": "checked",
        "runtime": "available",
        "discovery": "channels_found" if channels else "no_channels",
        "supported_family": "present" if supported else "absent",
        "supported_can_channels": sum(
            bool(c.channelBusCapabilities & xl.XL_BusCapabilities.XL_BUS_ACTIVE_CAP_CAN)
            for c in supported
        ),
        "physical_readiness": "not_checked",
        "channel_activation": "not_requested",
    }
    if include_identity:
        report["devices"] = [
            {
                "name": c.name.decode("utf-8", errors="replace"),
                "serial": c.serialNumber,
                "channel": c.hwChannel,
                "global_index": c.channelIndex,
                "transceiver": c.transceiverName.decode("utf-8", errors="replace"),
                "identity": "driver-reported; not ECU identity",
            }
            for c in channels
        ]
    return report


def devices():
    return discovery(include_identity=True)["devices"]


def guarded_bus_class(base, xl):
    """Pinned python-can extension points; never silently share channel setup.

    The upstream default ignores non-frame controller events and send() drops
    the accepted-message count. This tracer must preserve those failure signals.
    """

    class GuardedVectorBus(base):
        def __init__(self, **kwargs):
            self._cansim_closed = False
            self._cansim_driver_open = False
            try:
                super().__init__(**kwargs)
            except BaseException:
                self._is_shutdown = True
                if not self._cansim_closed:
                    self._cansim_closed = True
                    handle = getattr(self, "port_handle", None)
                    try:
                        if handle is not None and handle.value != -1:
                            self.xldriver.xlClosePort(handle)
                    finally:
                        if self._cansim_driver_open:
                            self.xldriver.xlCloseDriver()
                raise

        def _find_global_channel_idx(self, channel, serial, app_name, channel_configs):
            self._cansim_driver_open = True
            matches = [
                c
                for c in channel_configs
                if c.serial_number == serial and c.hw_channel == channel
            ]
            if len(matches) != 1:
                raise ValueError(
                    "Vector serial/channel is missing or ambiguous; no automatic choice"
                )
            c = matches[0]
            if c.hw_type != xl.XL_HardwareType.XL_HWTYPE_VN1640:
                raise ValueError(
                    "this tracer targets the VN1640/VN1640A hardware family"
                )
            if (
                not c.channel_bus_capabilities
                & xl.XL_BusCapabilities.XL_BUS_ACTIVE_CAP_CAN
            ):
                raise ValueError(
                    "selected Vector channel has no active CAN transceiver capability"
                )
            return c.channel_index

        def _check_can_settings(self, **kwargs):
            # Invoked by the pinned constructor before xlActivateChannel.
            # Refuse shared init ownership even if the existing bitrate matches.
            if self.permission_mask != self.mask:
                raise ValueError(
                    "Vector channel initialization is owned elsewhere; stop the other measurement"
                )
            super()._check_can_settings(**kwargs)
            self._set_output_mode(channel_mask=self.mask, listen_only=self._listen_only)

        def handle_can_event(self, event):
            if event.tag == xl.XL_EventTags.XL_CHIP_STATE:  # noqa: SIM102 -- vendor event union discriminator
                if (
                    event.tagData.chipState.busStatus
                    != xl.XL_BusStatus.XL_CHIPSTAT_ERROR_ACTIVE
                ):
                    raise OSError(
                        f"Vector controller fault state {event.tagData.chipState.busStatus}"
                    )

        def handle_canfd_event(self, event):
            tags = xl.XL_CANFD_RX_EventTags
            if event.tag in (tags.XL_CAN_EV_TAG_RX_ERROR, tags.XL_CAN_EV_TAG_TX_ERROR):
                raise OSError(f"Vector CAN FD error event {event.tag}")
            if event.tag == tags.XL_CAN_EV_TAG_CHIP_STATE:  # noqa: SIM102 -- vendor event union discriminator
                if (
                    event.tagData.canChipState.busStatus
                    != xl.XL_BusStatus.XL_CHIPSTAT_ERROR_ACTIVE
                ):
                    raise OSError(
                        f"Vector controller fault state {event.tagData.canChipState.busStatus}"
                    )

        def shutdown(self):
            if self._cansim_closed:
                return
            self._cansim_closed = True
            self._is_shutdown = True
            errors = []
            for call, args in (
                (self.xldriver.xlDeactivateChannel, (self.port_handle, self.mask)),
                (self.xldriver.xlClosePort, (self.port_handle,)),
                (self.xldriver.xlCloseDriver, ()),
            ):
                try:
                    call(*args)
                except Exception as error:  # noqa: BLE001 -- preserve failure at the outer I/O boundary
                    errors.append(error)
            if errors:
                raise ExceptionGroup(
                    "Vector close incomplete; no automatic retry", errors
                )

    return GuardedVectorBus


class VectorPort:
    def __init__(self, bus, monitor_only):
        self.bus, self.monitor_only, self.closed = bus, monitor_only, False
        self.fault = None

    def _healthy(self):
        if self.closed or self.fault:
            raise OSError(f"Vector port closed/faulted: {self.fault or 'closed'}")

    def send(self, frame):
        from can import Message

        self._healthy()
        if self.monitor_only:
            raise ValueError("monitor port has no transmit authority")
        try:
            message = Message(
                arbitration_id=frame.identifier,
                is_extended_id=frame.extended,
                is_fd=frame.fd,
                bitrate_switch=frame.brs,
                data=frame.data,
                check=True,
            )
            # python-can 4.6.1 send() does not inspect this count. Zero is not
            # a successful submission, and an exception is not permission to retry.
            if self.bus._send_sequence([message]) != 1:
                raise OSError("Vector did not acknowledge exactly one queued message")
        except BaseException as error:
            self.fault = str(error)
            raise

    def receive(self, timeout):
        self._healthy()
        try:
            m = self.bus.recv(timeout=timeout)
            if m is None:
                return None
            return self._observation(m)
        except BaseException as error:
            self.fault = str(error)
            raise

    def _observation(self, m):
        raw = {
            "id": m.arbitration_id,
            "extended": m.is_extended_id,
            "fd": m.is_fd,
            "brs": m.bitrate_switch,
            "esi": m.error_state_indicator,
            "remote": m.is_remote_frame,
            "error": m.is_error_frame,
            "is_rx": m.is_rx,
            "length": m.dlc,
            "data_hex": bytes(m.data).hex(),
            "driver_timestamp_seconds": m.timestamp,
            "host_receipt_monotonic_ns": time.monotonic_ns(),
            "clock": "python-can XL time mapped to host epoch; synchronization unproven",
            "channel": m.channel,
        }
        if not m.is_remote_frame and m.dlc != len(m.data):
            raise SourceFault("Vector reported inconsistent DLC and data length", raw)
        if m.is_error_frame or m.error_state_indicator:
            raise SourceFault(
                "Vector reported an error frame or error-passive sender", raw
            )
        frame = (
            None
            if m.is_remote_frame
            else Frame(
                m.arbitration_id,
                m.is_extended_id,
                m.is_fd,
                m.bitrate_switch,
                bytes(m.data),
            )
        )
        return Observation(frame, canonical(raw))

    def check_health(self):
        from can import CanProtocol
        from can.interfaces.vector import xldefine
        from can.interfaces.vector.exceptions import VectorOperationError

        self._healthy()
        try:
            for _ in range(4096):
                try:
                    # recv(0) also returns None after a benign controller event;
                    # only the XL empty-queue result establishes this drain end.
                    m = (
                        self.bus._recv_canfd()
                        if self.bus.protocol == CanProtocol.CAN_FD
                        else self.bus._recv_can()
                    )
                except VectorOperationError as error:
                    if error.error_code == xldefine.XL_Status.XL_ERR_QUEUE_IS_EMPTY:
                        return
                    raise
                if m is not None:
                    self._observation(m)
            raise OSError("pre-dispatch XL queue did not drain within 4096 events")
        except BaseException as error:
            self.fault = str(error)
            raise

    def close(self):
        if not self.closed:
            self.closed = True
            self.bus.shutdown()


def open_vector(target, monitor_only):
    target.require_physical()
    base, _, xl = _driver()
    bus = guarded_bus_class(base, xl)(
        channel=target.channel,
        serial=target.serial,
        app_name=None,
        bitrate=target.bitrate,
        fd=target.fd,
        data_bitrate=target.data_bitrate,
        listen_only=monitor_only,
        receive_own_messages=True,
        rx_queue_size=16384,
    )
    return VectorPort(bus, monitor_only)
