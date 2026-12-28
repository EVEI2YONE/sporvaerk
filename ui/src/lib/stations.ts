// Pure helpers for the profile form: a station list is typed as one "u thickness" pair per
// line (millimetres), which round-trips to the backend's Station shape.

import type { Station } from './api';

export function parseStations(text: string): Station[] {
  const stations: Station[] = [];
  const lines = text.split('\n');
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    if (line === '') continue;
    const parts = line.split(/[\s,]+/);
    if (parts.length !== 2) {
      throw new Error(`line ${i + 1}: expected "u thickness", e.g. "0 20"`);
    }
    const u = Number(parts[0]);
    const thickness = Number(parts[1]);
    if (!Number.isFinite(u) || !Number.isFinite(thickness)) {
      throw new Error(`line ${i + 1}: both values must be numbers`);
    }
    if (thickness <= 0) {
      throw new Error(`line ${i + 1}: thickness must be positive`);
    }
    stations.push({ u, thickness_mm: thickness });
  }
  return stations;
}

/** The axis angle in degrees; a comma works as the decimal mark. */
export function parseAxis(text: string): number {
  const deg = Number(text.trim().replace(',', '.') || NaN);
  if (!Number.isFinite(deg)) throw new Error('axis angle must be a number of degrees');
  return deg;
}

export function formatDepths(depths: number[]): string {
  return depths.length === 0 ? '' : depths.map((d) => d.toFixed(1)).join(' / ') + ' mm';
}
