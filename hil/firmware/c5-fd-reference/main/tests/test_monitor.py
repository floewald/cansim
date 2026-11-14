"""Run the passive firmware on the Mac against a fake driver and the real SDK types."""
import argparse
import importlib.util
import os
import subprocess
import tempfile
from pathlib import Path

TEST_DIR = Path(__file__).resolve().parent
# Only the platform glue is replaced. The controller config, callbacks, frame
# layout, flags and DLC conversion are all from the selected SDK headers.
PLATFORM_HEADERS = {
    "esp_attr.h": "#define IRAM_ATTR\n",
    "esp_err.h": """#pragma once
typedef int esp_err_t;
#define ESP_OK 0
const char *esp_err_to_name(esp_err_t result);
""",
    "esp_log.h": """#include <stdio.h>
#define ESP_LOGI(tag, ...) do { printf("%s: ", tag); printf(__VA_ARGS__); puts(""); } while (0)
#define ESP_LOGE ESP_LOGI
""",
    "soc/soc_caps.h": "#define SOC_TWAI_SUPPORT_FD 1\n",
    "soc/clk_tree_defs.h": "#pragma once\n",
    "sdkconfig.h": "#pragma once\n",
    "hal/assert.h": "#include <assert.h>\n#define HAL_ASSERT assert\n",
    "hal/gpio_types.h": "typedef int gpio_num_t;\n",
    "freertos/FreeRTOS.h": "#define pdMS_TO_TICKS(ms) (ms)\n",
    "freertos/task.h": "void vTaskDelay(unsigned ticks);\n",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", required=True, type=Path, help="ESP-IDF v5.5.5 root")
    sdk = parser.parse_args().sdk.resolve()
    with tempfile.TemporaryDirectory() as tmp:
        build = Path(tmp)
        for name, body in PLATFORM_HEADERS.items():
            path = build / name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_text(body)
        binary = build / "monitor-test"
        subprocess.run([
            os.environ.get("CC", "cc"), "-std=gnu11", "-Wall", "-Wextra", "-Werror",
            "-Wno-unused-parameter", "-fsanitize=address,undefined",
            "-DC5_REFERENCE_LISTEN_ONLY=1", "-DC5_REFERENCE_RX_GPIO=4",
            "-DC5_REFERENCE_NOMINAL_BITRATE=500000", "-DC5_REFERENCE_DATA_BITRATE=2000000",
            "-I", str(build), "-I", str(sdk / "components/esp_driver_twai/include"),
            "-I", str(sdk / "components/hal/include"), str(TEST_DIR / "monitor_test.c"),
            "-o", str(binary),
        ], check=True)
        cases = ("empty", "frames", "create", "filter", "callbacks", "enable", "enable-stop",
                 "stop", "delete", "filter-delete")
        for case in cases:
            result = subprocess.run([binary, case], check=True, capture_output=True, text=True)
            if case == "frames":
                samples = result.stdout
                extract_path = TEST_DIR.parents[1] / "tools/extract.py"
                spec = importlib.util.spec_from_file_location("extract", extract_path)
                extractor = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(extractor)
                parsed = extractor.extract(samples)
                assert parsed["stored"] == 16 and parsed["over_capacity"] == 1
                assert parsed["records"][0]["data"] == "01" * 12
                for fragment in (
                        "stored=16 over_capacity=1 read_errors=1 error_callbacks=2",
                        "bus_error_flags=0x4", "hardware_loss=unknown",
                        "fd=1 brs=1 esi=0 dlc=9 length=12 data=" + "01" * 12,
                        "ide=1 rtr=0 fd=1 brs=0 esi=1 dlc=15 length=64 data=" + "02" * 64,
                        "fd=0 brs=0 esi=0 dlc=15 length=8 data=" + "03" * 8 + "\n",
                        "rtr=1 fd=0 brs=0 esi=0 dlc=5 length=0 data=\n",
                ):
                    assert fragment in samples, samples
    print(f"Passed {len(cases)} passive monitor cases with SDK TWAI types and fake hardware")


if __name__ == "__main__":
    main()
