import type { ChartViewportState } from "./chartViewport";

export interface ChartGestureSnapshot { viewport: ChartViewportState; latest: number; }
interface Options {
  width: number; lanes: number;
  read: () => ChartGestureSnapshot;
  onPan: (origin: ChartGestureSnapshot, fraction: number) => void;
  onZoom: (factor: number, anchor: number) => void;
}

export function wheelZoomFactor(delta: number, mode: number, pageHeight: number): number | null {
  if (!Number.isFinite(delta) || delta === 0 || ![0, 1, 2].includes(mode)) return null;
  if (mode === 2 && (!Number.isFinite(pageHeight) || pageHeight <= 0)) return null;
  const pixels = delta * (mode === 1 ? 16 : mode === 2 ? pageHeight : 1);
  // Bound a single wheel event so different devices cannot jump across history.
  return Math.exp(Math.max(-240, Math.min(240, pixels)) * 0.002);
}

export function bindChartGestures(svg: SVGSVGElement, options: Options): () => void {
  const plotWidth = options.width - 70;
  let drag: { id: number; clientX: number; x: number; origin: ChartGestureSnapshot; moved: boolean } | null = null;
  let suppressClick = false;
  const modified = (event: MouseEvent) => event.ctrlKey || event.metaKey || event.altKey || event.shiftKey;
  const point = (event: MouseEvent) => {
    if (!Number.isFinite(event.clientX) || !Number.isFinite(event.clientY)) return null;
    try {
      const matrix = svg.getScreenCTM();
      if (!matrix) return null;
      const screen = svg.createSVGPoint();
      screen.x = event.clientX; screen.y = event.clientY;
      const local = screen.matrixTransform(matrix.inverse());
      return Number.isFinite(local.x) && Number.isFinite(local.y) ? local : null;
    } catch { return null; }
  };
  const inside = (local: DOMPoint | null) => {
    if (!local || plotWidth <= 0 || local.x < 56 || local.x > options.width - 14) return false;
    const lane = Math.floor(local.y / 138), y = local.y - lane * 138;
    return lane >= 0 && lane < options.lanes && y >= 24 && y <= 110;
  };
  const release = () => {
    const current = drag; drag = null;
    if (current && svg.hasPointerCapture(current.id)) svg.releasePointerCapture(current.id);
  };
  const down = (event: PointerEvent) => {
    // A fresh press must never inherit suppression from a previous drag whose
    // release happened outside the chart and produced no click here.
    suppressClick = false;
    if (drag || event.button !== 0 || !event.isPrimary || !["mouse", "pen"].includes(event.pointerType) || modified(event)) return;
    if ((event.target as Element | null)?.closest?.("[data-raw-sequence]")) return;
    const local = point(event);
    if (!inside(local) || !local) return;
    svg.setPointerCapture(event.pointerId);
    svg.focus({ preventScroll: true });
    drag = { id: event.pointerId, clientX: event.clientX, x: local.x, origin: options.read(), moved: false };
  };
  const move = (event: PointerEvent) => {
    if (!drag || event.pointerId !== drag.id) return;
    const local = point(event);
    if (!local || (!drag.moved && Math.abs(event.clientX - drag.clientX) < 4)) return;
    drag.moved = true;
    // Use the original range on every move: growing intake and event frequency
    // must not compound displacement or move the gesture's time reference.
    options.onPan(drag.origin, -(local.x - drag.x) / plotWidth);
  };
  const up = (event: PointerEvent) => {
    if (!drag || event.pointerId !== drag.id) return;
    suppressClick = drag.moved;
    release();
  };
  const cancel = (event: PointerEvent) => {
    if (!drag || event.pointerId !== drag.id) return;
    suppressClick = false; release();
  };
  const click = (event: MouseEvent) => {
    if (!suppressClick || event.detail === 0) return;
    suppressClick = false;
    event.preventDefault(); event.stopImmediatePropagation();
  };
  const wheel = (event: WheelEvent) => {
    if (drag || modified(event) || !event.cancelable) return;
    const local = point(event);
    if (!inside(local) || !local) return;
    const factor = wheelZoomFactor(event.deltaY, event.deltaMode, svg.getBoundingClientRect().height);
    if (factor === null) return;
    event.preventDefault();
    options.onZoom(factor, (local.x - 56) / plotWidth);
  };
  // React/browser passive wheel defaults cannot guarantee that page scrolling
  // stops. Only eligible plot gestures are consumed by this native listener.
  const wheelOptions: AddEventListenerOptions = { passive: false };
  svg.addEventListener("pointerdown", down);
  svg.addEventListener("pointermove", move);
  svg.addEventListener("pointerup", up);
  svg.addEventListener("pointercancel", cancel);
  svg.addEventListener("lostpointercapture", cancel);
  svg.addEventListener("click", click, true);
  svg.addEventListener("wheel", wheel, wheelOptions);
  return () => {
    release(); suppressClick = false;
    svg.removeEventListener("pointerdown", down);
    svg.removeEventListener("pointermove", move);
    svg.removeEventListener("pointerup", up);
    svg.removeEventListener("pointercancel", cancel);
    svg.removeEventListener("lostpointercapture", cancel);
    svg.removeEventListener("click", click, true);
    svg.removeEventListener("wheel", wheel, wheelOptions);
  };
}
