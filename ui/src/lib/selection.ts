// Multi-selection and grouping on the 2D plane: which items are picked, which belong together,
// and how a move, turn or resize of the pick changes them. No DOM here, so vitest settles it.

import type { Cut, Label, Placement, Point } from './api';
import { normaliseDegrees } from './layout';

/** Everything on the plane that can be selected. */
export interface PlaneItems {
  placements: Placement[];
  channels: Cut[];
  labels: Label[];
}

/** A change to the pick: resize and turn about a centre, then shift. */
export interface Transform {
  dx?: number;
  dy?: number;
  deg?: number;
  scale?: number;
}

/** Keys: `t<tool id>`, `c<channel index>` (bin finger hole) and `l<label index>`. */
function groups(items: PlaneItems): Map<string, number | null | undefined> {
  return new Map([
    ...items.placements.map((p) => [`t${p.tool_id}`, p.group] as const),
    ...items.channels.map((c, i) => [`c${i}`, c.group] as const),
    ...items.labels.map((l, i) => [`l${i}`, l.group] as const),
  ]);
}

export function allKeys(items: PlaneItems): Set<string> {
  return new Set(groups(items).keys());
}

/** The keys, grown to the whole of every group they touch. */
export function withGroups(items: PlaneItems, keys: Iterable<string>): Set<string> {
  const of = groups(items);
  const picked = new Set([...keys].filter((k) => of.has(k)));
  const touched = new Set([...picked].map((k) => of.get(k)).filter((g) => g != null));
  for (const [k, g] of of) if (g != null && touched.has(g)) picked.add(k);
  return picked;
}

/** Shift+click: add the item (with its group), or take it out if it is already picked. */
export function toggleKey(items: PlaneItems, selected: Set<string>, key: string): Set<string> {
  const whole = withGroups(items, [key]);
  const out = new Set(selected);
  for (const k of whole) {
    if (selected.has(key)) out.delete(k);
    else out.add(k);
  }
  return out;
}

function mapItems(
  items: PlaneItems,
  picked: (key: string) => boolean,
  change: {
    tool: (p: Placement) => Placement;
    channel: (c: Cut) => Cut;
    label: (l: Label) => Label;
  },
): PlaneItems {
  return {
    placements: items.placements.map((p) => (picked(`t${p.tool_id}`) ? change.tool(p) : p)),
    channels: items.channels.map((c, i) => (picked(`c${i}`) ? change.channel(c) : c)),
    labels: items.labels.map((l, i) => (picked(`l${i}`) ? change.label(l) : l)),
  };
}

/** Group the pick under a new number, or (`join` false) take it out of its groups. */
export function regroup(items: PlaneItems, keys: Set<string>, join: boolean): PlaneItems {
  const group = join ? Math.max(0, ...[...groups(items).values()].map((g) => g ?? 0)) + 1 : null;
  const set = <T>(v: T): T => ({ ...v, group });
  return mapItems(items, (k) => keys.has(k), { tool: set, channel: set, label: set });
}

/** Move, turn and resize the picked items about `centre`. A channel pinned to a picked tool
 *  goes with it. */
export function transformItems(
  items: PlaneItems,
  keys: Set<string>,
  centre: Point,
  { dx = 0, dy = 0, deg = 0, scale = 1 }: Transform,
): PlaneItems {
  const cos = Math.cos((deg * Math.PI) / 180);
  const sin = Math.sin((deg * Math.PI) / 180);
  const at = (x: number, y: number): Point => ({
    x: centre.x + ((x - centre.x) * cos - (y - centre.y) * sin) * scale + dx,
    y: centre.y + ((x - centre.x) * sin + (y - centre.y) * cos) * scale + dy,
  });
  const size = (v: number | null | undefined) => (v == null ? v : v * scale);
  const moved = (x_mm: number, y_mm: number) => {
    const p = at(x_mm, y_mm);
    return { x_mm: p.x, y_mm: p.y };
  };
  const riding = new Set(
    items.channels.flatMap((c, i) => (c.pinned_to && keys.has(`t${c.pinned_to}`) ? [`c${i}`] : [])),
  );
  return mapItems(items, (k) => keys.has(k) || riding.has(k), {
    tool: (p) => ({
      ...p,
      ...moved(p.x_mm, p.y_mm),
      rotation_deg: normaliseDegrees(p.rotation_deg + deg),
      ...(scale === 1 ? {} : { scale: (p.scale ?? 1) * scale }),
    }),
    channel: (c) => ({
      ...c,
      ...at(c.x, c.y),
      rotation: normaliseDegrees(c.rotation + deg),
      radius: c.radius * scale,
      width: size(c.width),
      height: size(c.height),
      corner_radius: size(c.corner_radius),
    }),
    label: (l) => ({
      ...l,
      ...moved(l.x_mm, l.y_mm),
      rotation_deg: normaliseDegrees(l.rotation_deg + deg),
      size_mm: l.size_mm * scale,
    }),
  });
}
