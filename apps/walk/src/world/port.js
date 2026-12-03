// The WorldView port (SPEC §6.2, ECS §13). The shell and the canvas consume this shape only;
// the simulation behind it (bevy_ecs in wasm) is replaceable, and a canvas-2D fallback can
// draw the same view.

/**
 * @typedef {{mode: string, position: [number, number, number], target?: [number, number, number],
 *            yaw?: number, pitch?: number, fov?: number}} CameraView
 * @typedef {{id?: any, kind: string, floor?: number,
 *            transform?: [number, number, number], position?: [number, number, number],
 *            size: [number, number], facing: number, tint: string,
 *            material?: string, label: string}} NodeView
 * @typedef {{kind: string, floor: number, state: string}} VerticalView
 * @typedef {{id?: any, kind: string, anchor: [number, number, number], text: string}} OverlayView
 * @typedef {{camera: CameraView, nodes: NodeView[], sprites?: NodeView[],
 *            vertical?: VerticalView[], overlays: OverlayView[], highlight?: any,
 *            floor?: number, room?: any}} FrameView
 * @typedef {{width: number, height: number, scale: number}} Viewport
 */

/**
 * The wall index out of an InteractableId, or null when it is not a wall. Reads the serde shape
 * the ECS now emits (`{kind: "wall", id: 3}`) and keeps the legacy `{Wall: 3}` fallback.
 * @param {any} id
 * @returns {number|null}
 */
export function wallIndexOf(id) {
  if (id && typeof id === "object") {
    if (id.kind === "wall" && Number.isInteger(id.id)) return id.id;
    if (Number.isInteger(id.Wall)) return id.Wall;
  }
  return null;
}

/**
 * The room index out of an InteractableId, or null when it is not a room.
 * @param {any} id
 * @returns {number|null}
 */
export function roomIndexOf(id) {
  if (id && typeof id === "object") {
    if (id.kind === "room" && Number.isInteger(id.id)) return id.id;
    if (Number.isInteger(id.Room)) return id.Room;
  }
  return null;
}
