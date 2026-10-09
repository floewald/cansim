import { invoke as nativeInvoke, isTauri } from "@tauri-apps/api/core";
import type { LatestMessageSnapshot } from "./LatestMessages";

// Preview is an explicit read-only presentation mode, even inside Tauri.
// Never fall through to native commands when a preview request is unsupported.
export const browserPreview = typeof window !== "undefined"
  && new URLSearchParams(window.location.search).get("preview") === "1";
interface PreviewPage { rows: unknown[]; hasMore: boolean; [key: string]: unknown; }
interface PreviewReport { preset: string; sessionId: string; tracePage: PreviewPage; latestMessages: LatestMessageSnapshot; [key: string]: unknown; }
let data: Promise<PreviewReport[]> | undefined;
let nextSession = 0;
const sessions = new Map<string, { page: PreviewPage; offset: number }>();
function reports(): Promise<PreviewReport[]> {
  return data ??= (async () => {
    const response = await fetch("/browser-preview.json");
    if (!response.ok) throw new Error("Generate preview data with npm run preview:data first.");
    const bundle = await response.json();
    if (bundle.version !== 2 || !Array.isArray(bundle.reports) || bundle.reports.length > 2
      || !bundle.reports.every((report: PreviewReport) => typeof report.preset === "string"
        && Array.isArray(report.tracePage?.rows) && report.tracePage.rows.length <= 256
        && report.tracePage.hasMore === false
        && Array.isArray(report.latestMessages?.rows) && report.latestMessages.rows.length <= 128
        && [report.latestMessages.referenceNanos, report.latestMessages.totalObservations,
          report.latestMessages.omittedObservations].every(value => typeof value === "string" && /^(0|[1-9]\d*)$/.test(value)))) throw new Error("Unsupported preview snapshot. Regenerate browser data.");
    return bundle.reports;
  })();
}
function pageFor(session: { page: PreviewPage; offset: number }): PreviewPage {
  const rows = session.page.rows.slice(session.offset, session.offset + 4);
  session.offset += rows.length;
  return structuredClone({ ...session.page, rows, hasMore: session.offset < session.page.rows.length });
}
export async function invoke<T = unknown>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!browserPreview) {
    if (isTauri()) return nativeInvoke<T>(command, args);
    throw new Error("Desktop bridge unavailable. For read-only browser mode open ?preview=1.");
  }
  if (command !== "run_motor_preset" && command !== "load_next_trace_page") {
    throw new Error(`${command} is unavailable in browser preview.`);
  }
  if (command === "load_next_trace_page") {
    const session = sessions.get(String(args?.sessionId));
    if (!session) throw new Error("Unknown preview session; select a preset again.");
    return pageFor(session) as T;
  }
  const source = (await reports()).find(report => report.preset === args?.preset);
  if (!source) throw new Error("Unknown preview preset.");
  const sessionId = `preview-${++nextSession}`;
  const session = { page: source.tracePage, offset: 0 };
  // A repeated selection has its own cursor. Bound retained presentations too.
  if (sessions.size >= 16) sessions.delete(sessions.keys().next().value!);
  sessions.set(sessionId, session);
  return { ...structuredClone(source), sessionId, tracePage: pageFor(session) } as T;
}
