// Software-only visual acceptance surface: real shell/components, synthetic
// native DTOs, and an IPC replacement that refuses every physical mutation.
import {useState} from "react";
import {createRoot} from "react-dom/client";
import {GuardedV2Monitor} from "../src/GuardedV2Monitor";
import {WorkbenchShell} from "../src/WorkbenchShell";
import "../src/styles.css";
function Preview() {
  const [appearance,setAppearance] = useState<"light"|"dark"|"system">("dark");
  const [settings,setSettings] = useState(false), [charts,setCharts] = useState(true), [traces,setTraces] = useState(true);
  return <WorkbenchShell workspace="operate" onWorkspaceChange={() => {}} appearance={appearance} onAppearanceChange={setAppearance}
    settingsOpen={settings} onToggleSettings={() => setSettings(!settings)} physicalToolsVisited={false}
    chartsVisible={charts} tracesVisible={traces} onChartsVisibleChange={setCharts} onTracesVisibleChange={setTraces}
    onRestorePanes={() => {setCharts(true);setTraces(true);}}
    toolbar={<span>Software-only preview · synthetic fixture · all connection/control operations refused</span>}>
      <GuardedV2Monitor/>
  </WorkbenchShell>;
}
createRoot(document.getElementById("root")!).render(<Preview/>);
