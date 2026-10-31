import importlib.util
import hashlib
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("build_image", Path(__file__).parents[1] / "tools/build-image.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class BuildInputs(unittest.TestCase):
    def test_no_driver_marker_requires_full_rtc_panic_profile(self):
        module.validate_diagnostic_options('physical-guarded', True, True, True, False, True)
        for args in [('physical-guarded', True, True, False, False, True),
                     ('physical-guarded', True, True, True, True, True),
                     ('physical-rx', True, True, True, False, True)]:
            with self.assertRaises(ValueError): module.validate_diagnostic_options(*args)

    def test_failure_only_requires_explicit_panic_raw_profile(self):
        module.validate_diagnostic_options('physical-guarded', True, True, True, True)
        for args in [('physical-guarded', True, True, False, True),
                     ('physical-guarded', True, False, True, True),
                     ('physical-rx', True, True, True, True)]:
            with self.assertRaises(ValueError): module.validate_diagnostic_options(*args)

    def test_panic_defaults_are_in_source_hashes(self):
        name = 'hil/firmware/rust-gateway/sdkconfig.panic-uart.defaults'
        hashes = module.source_hashes()
        self.assertEqual(hashes[name], hashlib.sha256((module.REPO / name).read_bytes()).hexdigest())

    def test_uses_cmake_selected_python_not_other_installed_venvs(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            p = root / 'espressif/python_env/idf5.5_py3.14_env/bin/python'
            p.parent.mkdir(parents=True)
            p.touch()
            self.assertEqual(module.sdk_python(f'PYTHON:UNINITIALIZED={p}\n', root), p)
            for cache in ('', 'PYTHON:UNINITIALIZED=/usr/bin/python\n',
                          f'PYTHON:UNINITIALIZED={p}\nPYTHON:UNINITIALIZED={p}\n'):
                with self.assertRaises(ValueError): module.sdk_python(cache, root)
    def test_panic_uart_is_opt_in_and_config_is_not_interchangeable(self):
        module.validate_diagnostic_options('physical-guarded', True, True, True)
        for profile, breadcrumbs, substages in [('safe', True, True), ('physical-rx', True, True),
                                                ('physical-guarded', False, True), ('physical-guarded', True, False)]:
            with self.assertRaises(ValueError):
                module.validate_diagnostic_options(profile, breadcrumbs, substages, True)
        text = '\n'.join(['CONFIG_IDF_TARGET="esp32"', 'CONFIG_FREERTOS_HZ=1000',
            'CONFIG_ESP_MAIN_TASK_STACK_SIZE=16384', 'CONFIG_ESP_CONSOLE_UART_DEFAULT=y',
            'CONFIG_ESP_CONSOLE_UART_NUM=0', 'CONFIG_ESP_CONSOLE_UART_BAUDRATE=115200',
            'CONFIG_ESP_SYSTEM_PANIC_PRINT_REBOOT=y', 'CONFIG_ESP_COREDUMP_ENABLE_TO_NONE=y', 'CONFIG_LOG_DEFAULT_LEVEL=0',
            'CONFIG_BOOTLOADER_LOG_LEVEL=0', 'CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ=160',
            'CONFIG_BOOTLOADER_WDT_ENABLE=y', 'CONFIG_BOOTLOADER_WDT_TIME_MS=9000',
            'CONFIG_ESP_INT_WDT=y', 'CONFIG_ESP_INT_WDT_TIMEOUT_MS=300', 'CONFIG_ESP_INT_WDT_CHECK_CPU1=y',
            'CONFIG_ESP_TASK_WDT_EN=y', 'CONFIG_ESP_TASK_WDT_INIT=y', 'CONFIG_ESP_TASK_WDT_TIMEOUT_S=5',
            'CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU0=y', 'CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU1=y',
            '# CONFIG_ESP_TASK_WDT_PANIC is not set'])
        module.validate_config(text, panic_uart=True)
        with self.assertRaises(ValueError): module.validate_config(text)
        for item in ('CONFIG_ESP_CONSOLE_UART_NUM=0', 'CONFIG_ESP_CONSOLE_UART_BAUDRATE=115200',
                     'CONFIG_ESP_SYSTEM_PANIC_PRINT_REBOOT=y', 'CONFIG_ESP_COREDUMP_ENABLE_TO_NONE=y'):
            with self.assertRaises(ValueError): module.validate_config(text.replace(item, ''), panic_uart=True)
        with self.assertRaises(ValueError): module.validate_config(text + '\nCONFIG_ESP_CONSOLE_NONE=y', panic_uart=True)
    def test_raw_substages_are_only_enabled_with_explicit_guarded_breadcrumbs(self):
        module.validate_diagnostic_options('physical-guarded', True, True)
        for profile, breadcrumbs in [('safe', True), ('physical-rx', True), ('physical-guarded', False)]:
            with self.assertRaises(ValueError):
                module.validate_diagnostic_options(profile, breadcrumbs, True)
    def test_retained_journal_is_in_noload_section_at_exact_size(self):
        header = "  3 .rtc_noinit 00000064 50000000 50000000 0006c000 2**2\n                  ALLOC\n"
        symbols = "50000000 g O .rtc_noinit 00000064 CANSIM_R5_RTC_WORDS\n"
        module.validate_rtc_section(header, symbols)
        for bad_header, bad_symbols in [(header.replace("ALLOC", "ALLOC, LOAD"), symbols),
                                        (header, symbols.replace(".rtc_noinit", ".dram0.bss")),
                                        (header, symbols.replace("00000064", "00000060")),
                                        (header, "")]:
            with self.assertRaises(ValueError): module.validate_rtc_section(bad_header, bad_symbols)

    def test_only_explicit_guarded_elf_may_link_controller_transmit(self):
        module.validate_symbols(set(), "safe")
        module.validate_symbols({"twai_start"}, "physical-rx")
        module.validate_symbols({"twai_start", "twai_transmit"}, "physical-guarded")
        for profile, names in [("safe", {"twai_start"}), ("physical-rx", {"twai_start", "twai_transmit"}),
                               ("physical-guarded", {"twai_start"}), ("physical-guarded", {"twai_transmit"})]:
            with self.assertRaises(ValueError): module.validate_symbols(names, profile)

    def test_flash_layout_is_exact_not_any_three_images(self):
        value = {"flash_files": module.EXPECTED_FLASH,
                 "flash_settings": {"flash_mode": "dio", "flash_size": "2MB", "flash_freq": "40m"}}
        module.validate_flash(value)
        for key in ("0x1000", "0x8000", "0x10000"):
            bad = dict(value, flash_files=dict(module.EXPECTED_FLASH))
            bad["flash_files"][key] = "foreign.bin"
            with self.assertRaises(ValueError): module.validate_flash(bad)
        with self.assertRaises(ValueError): module.validate_flash({})

    def test_actual_sdkconfig_requires_binary_lane_and_same_clock_target(self):
        text = '\n'.join(['CONFIG_IDF_TARGET="esp32"', 'CONFIG_FREERTOS_HZ=1000',
            'CONFIG_ESP_MAIN_TASK_STACK_SIZE=16384', 'CONFIG_ESP_CONSOLE_NONE=y',
            'CONFIG_LOG_DEFAULT_LEVEL=0', 'CONFIG_BOOTLOADER_LOG_LEVEL=0',
            'CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ=160', 'CONFIG_BOOTLOADER_WDT_ENABLE=y',
            'CONFIG_BOOTLOADER_WDT_TIME_MS=9000', 'CONFIG_ESP_INT_WDT=y',
            'CONFIG_ESP_INT_WDT_TIMEOUT_MS=300', 'CONFIG_ESP_INT_WDT_CHECK_CPU1=y',
            'CONFIG_ESP_TASK_WDT_EN=y', 'CONFIG_ESP_TASK_WDT_INIT=y',
            'CONFIG_ESP_TASK_WDT_TIMEOUT_S=5', 'CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU0=y',
            'CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU1=y', '# CONFIG_ESP_TASK_WDT_PANIC is not set'])
        module.validate_config(text)
        for line in text.splitlines():
            with self.assertRaises(ValueError): module.validate_config(text.replace(line, ""))


if __name__ == "__main__": unittest.main()
