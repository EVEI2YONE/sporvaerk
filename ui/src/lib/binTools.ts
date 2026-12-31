// Shared tool selection and entry intent for the bin view: one list of tools with outlines
// (ticked = placed in this bin, active = shown in the per-tool settings), and one session
// descriptor so switching the active tool never reloads or replaces the board.

import type { BinResult, Placement, Point, SavedBin, Tool } from './api';
import { scaleCut, type Grid } from './layout';
import { addPlacement, removePlacement } from './layoutState';

/** A tool can be cut into a bin once its outline has at least three vertices. */
export function hasOutline(tool: { outline: Point[] }): boolean {
  return tool.outline.length >= 3;
}

/** A new tool made from a template: its shape resized by `s` about the tool's origin, named
 *  "knife copy" or "knife 80%". Thickness, so pocket depth, stays as measured. */
export function toolFromTemplate(tool: Tool, s: number, taken: { name: string }[]): Tool {
  const names = new Set(taken.map((t) => t.name.trim().toLowerCase()));
  const base = `${tool.name} ${s === 1 ? 'copy' : `${Math.round(s * 100)}%`}`;
  let name = base;
  for (let n = 2; names.has(name.toLowerCase()); n += 1) name = `${base} ${n}`;
  return {
    ...tool,
    name,
    outline: tool.outline.map((p) => ({ x: p.x * s, y: p.y * s })),
    stations: tool.stations.map((t) => ({ ...t, u: t.u * s })),
    finger_holes: tool.finger_holes.map((h) => ({ ...scaleCut(h, s), x: h.x * s, y: h.y * s })),
  };
}

/** Whether a tool is currently placed in this bin (its checkbox is ticked). */
export function isToolInBin(placements: Placement[], toolId: number): boolean {
  return placements.some((p) => p.tool_id === toolId);
}

/** The drawer's Tools rows: only tools with an outline, carrying distinct placed and active flags. */
export function buildToolRows<T extends { id: number; outline: Point[] }>(
  tools: T[],
  placements: Placement[],
  activeId: number | null,
) {
  return tools.filter(hasOutline).map((tool) => ({
    tool,
    placed: isToolInBin(placements, tool.id),
    active: tool.id === activeId,
  }));
}

/**
 * Add a tool to the board (checkbox tick or row click) or activate an already-placed row,
 * without reloading or replacing the board.
 */
export function addToolToBoard(
  placements: Placement[],
  toolId: number,
  activeId: number | null,
  outlines: Map<number, Point[]>,
  grid: Grid | null,
  insetMm: number,
  activate = false,
) {
  if (isToolInBin(placements, toolId)) {
    return activate
      ? { kind: 'activate' as const, placements, activeId: toolId }
      : { kind: 'noop' as const, placements, activeId };
  }
  const outline = outlines.get(toolId) ?? [];
  if (outline.length < 3) {
    return { kind: 'noop' as const, placements, activeId };
  }
  return {
    kind: 'fit' as const,
    placements: addPlacement(placements, toolId, outline, outlines, grid, insetMm),
    activeId:
      activate || activeId === null || !isToolInBin(placements, activeId) ? toolId : activeId,
  };
}

/**
 * Remove a tool from the board (shared by checkbox untick and the 2D plane's remove handle).
 * Removing the active tool moves active to a remaining placed tool; removing the last tool
 * discards the board while keeping an active tool id so the view stays open.
 */
export function removeToolFromBoard(
  placements: Placement[],
  toolId: number,
  activeId: number | null,
) {
  if (!isToolInBin(placements, toolId)) {
    return { kind: 'noop' as const, placements, activeId };
  }
  const rest = removePlacement(placements, toolId);
  if (rest.length === 0) {
    return {
      kind: 'discard' as const,
      placements: [] as Placement[],
      activeId: activeId ?? toolId,
    };
  }
  return {
    kind: 'fit' as const,
    placements: rest,
    activeId: activeId !== null && isToolInBin(rest, activeId) ? activeId : rest[0].tool_id,
  };
}

/** Keep active on a placed tool when undo/redo restores a non-empty board. */
export function activeForPlacements(
  placements: Placement[],
  activeId: number | null,
): number | null {
  if (placements.length === 0) return activeId;
  if (activeId !== null && isToolInBin(placements, activeId)) return activeId;
  return placements[0].tool_id;
}

/** How a keyed bin session opens or resumes across view stops. */
export type BinStart =
  | { kind: 'tool'; toolId: number }
  | { kind: 'saved'; binId: number; toolId: number }
  | { kind: 'new'; toolIds: number[]; activeId: number }
  | { kind: 'traced'; toolId: number; bin: BinResult };

export function startFromSavedBin(
  bin: Pick<SavedBin, 'id' | 'placements'>,
  tools: { id: number }[],
) {
  const first = bin.placements.find((p) => tools.some((t) => t.id === p.tool_id));
  return first ? { kind: 'saved' as const, binId: bin.id, toolId: first.tool_id } : null;
}

export function startFromNewBin(
  pickedIds: number[],
  tools: { id: number; outline: Point[] }[],
) {
  const available = tools.filter(hasOutline);
  const validIds = pickedIds.filter((id) => available.some((t) => t.id === id));
  const activeId = validIds[0] ?? available[0]?.id ?? tools[0]?.id ?? null;
  return activeId === null ? null : { kind: 'new' as const, toolIds: validIds, activeId };
}

/** Initial placements for a fresh new bin started from Home with pre-selected tools. */
export function seedNewBinPlacements(
  toolIds: number[],
  outlines: Map<number, Point[]>,
  insetMm: number,
): Placement[] {
  return toolIds.reduce<Placement[]>((list, id) => {
    const outline = outlines.get(id) ?? [];
    return outline.length < 3
      ? list
      : addPlacement(list, id, outline, outlines, { x: 1, y: 1 }, insetMm);
  }, []);
}

let pendingBinWrites: Promise<void> = Promise.resolve();

/** Serialise every bin store write (create, update, delete) across view mounts. */
export function queueBinWrite(task: () => Promise<void>): Promise<void> {
  const next = pendingBinWrites.then(task, task);
  pendingBinWrites = next.catch(() => {});
  return next;
}

/** Wait for every queued bin store write to settle. */
export function flushBinWrites(): Promise<void> {
  return pendingBinWrites;
}
