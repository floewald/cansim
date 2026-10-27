import snapshot from "./guarded-v2-native.json";
import setup from "./can-hardware-setup.json";
import chart from "./guarded-v2-chart.json";
const previewSnapshot = {...snapshot, captureOriginDeviceUs:chart.originUs, motorSamples:chart.samples};
export const browserPreview = false;
export async function invoke(command:string):Promise<unknown> {
  if (command === "list_guarded_v2_monitors") return [previewSnapshot];
  if (command === "get_guarded_v2_monitor") return previewSnapshot;
  if (command === "get_can_hardware_setup") return setup;
  throw new Error(`Software-only preview refuses ${command}. No native IPC or hardware access.`);
}
