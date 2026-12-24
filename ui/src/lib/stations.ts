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
  if (stations.length === 0) {
    throw new Error('give at least one station, e.g. "0 20"');
  }
  return stations;
}

export function formatDepths(depths: number[]): string {
  return depths.map((d) => d.toFixed(1)).join(' / ') + ' mm';
}
