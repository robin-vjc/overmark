import { invoke } from "@tauri-apps/api/core";
import type { EventCallback } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

const currentWindow = getCurrentWebviewWindow();

/** Label of the overlay on the primary monitor. */
export const PRIMARY_OVERLAY = "overlay-0";

/** Label of the overlay this page runs in. */
export const currentOverlay = currentWindow.label;

/** The primary overlay saves settings and switches all overlays between drawing and Select mode. */
export const isPrimaryWindow = currentOverlay === PRIMARY_OVERLAY;

/** An overlay's area on the desktop, in units that are the same for all overlays. */
export interface OverlayBounds {
  label: string;
  x: number;
  y: number;
  width: number;
  height: number;
  /** Desktop units per CSS pixel. */
  scale: number;
}

/** Distance from each edge of an overlay, in CSS pixels. */
export interface Insets {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

/** Listens to events the backend sends to this overlay only (`emit_to`). */
export function onWindowEvent<T>(event: string, handler: EventCallback<T>): void {
  void currentWindow.listen<T>(event, handler);
}

/** Typed wrappers for the Rust commands in `src-tauri/src`. */
export const backend = {
  overlayLabels: () => invoke<string[]>("overlay_labels"),
  overlayBounds: () => invoke<OverlayBounds[]>("overlay_bounds"),
  overlayInsets: () => invoke<Insets>("overlay_insets"),
  setDrawMode: (draw: boolean) => invoke<void>("set_draw_mode", { draw }),
  setHit: (hit: boolean) => invoke<void>("set_hit", { hit }),
  refreshHit: () => invoke<void>("refresh_hit"),
  hideOverlays: () => invoke<void>("hide_overlays"),
  quit: () => invoke<void>("quit"),
  historyPush: () => invoke<void>("history_push"),
  undo: () => invoke<void>("history_undo"),
  redo: () => invoke<void>("history_redo"),
  clearAll: () => invoke<void>("clear_all"),
};
