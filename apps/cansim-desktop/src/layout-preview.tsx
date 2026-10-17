import { createRoot } from "react-dom/client";
import { WorkbenchLayoutPreview } from "./WorkbenchLayoutPreview";
import "./styles.css";
import "./layout-preview.css";

createRoot(document.getElementById("root")!).render(<WorkbenchLayoutPreview/>);
