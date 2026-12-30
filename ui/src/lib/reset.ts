// What the layout plane remembers so a moved element can be put back: the position each
// placed tool and channel had before its last move — a drag, a turn, or a burst of nudges.

/** The position each element had before its last move, keyed by tool id or channel index. */
export type Prev<T> = Record<number, T>;

/** A drag or a turn: the latest move remembers where the element was just before it. */
export function rememberMove<T>(prev: Prev<T>, id: number, before: T): Prev<T> {
  return { ...prev, [id]: before };
}

/** A nudge: the first nudge of a burst remembers where the burst started; the rest of the
 *  burst keeps that position. `sinceLastMs` is null when the element was not nudged before. */
export function rememberNudge<T>(
  prev: Prev<T>,
  id: number,
  before: T,
  sinceLastMs: number | null,
  gapMs = 800,
): Prev<T> {
  if (prev[id] !== undefined && sinceLastMs !== null && sinceLastMs <= gapMs) return prev;
  return { ...prev, [id]: before };
}

/** Drop one element's remembered position (after a reset). */
export function forget<T>(prev: Prev<T>, id: number): Prev<T> {
  if (prev[id] === undefined) return prev;
  const next = { ...prev };
  delete next[id];
  return next;
}

/** Keep only the remembered positions of the elements still on the board. */
export function prune<T>(prev: Prev<T>, ids: number[]): Prev<T> {
  const keys = Object.keys(prev).map(Number);
  const kept = keys.filter((k) => ids.includes(k));
  if (kept.length === keys.length) return prev;
  const next: Prev<T> = {};
  for (const k of kept) next[k] = prev[k];
  return next;
}
