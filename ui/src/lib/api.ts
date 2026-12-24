// The HTTP client: the only place this app knows the backend's URLs and JSON shapes.

export interface Point {
  x: number;
  y: number;
}

export interface Station {
  u: number;
  thickness_mm: number;
}

/** A scoop: the cut the backend models for finger holes and channels (`sporvaerk_core::Cut`). */
export interface Cut {
  x: number;
  y: number;
  radius: number;
  shape: string;
  width?: number | null;
  height?: number | null;
  rotation: number;
  corner_radius?: number | null;
  depth_override?: number | null;
}

export interface Tool {
  id: number;
  name: string;
  thickness_mm: number | null;
  stations: Station[];
  /** The traced outline in millimetres, centred on the tool's own origin. */
  outline: Point[];
  profile_axis_deg?: number | null;
  profile_step_mm?: number | null;
  smoothed: boolean;
  smooth_level: number;
  finger_holes: Cut[];
}

export interface ProfileResponse {
  tool: Tool;
  step_mm: number;
  t_max: number;
  depths: number[];
}

/** What the backend reported about a generated solid, taken from the STL's headers. */
export interface BinInfo {
  volume: number;
  triangles: number;
  watertight: boolean;
  grid: string | null;
  rotations: string | null;
}

export interface BinResult extends BinInfo {
  url: string;
}

/** Bin options a caller may override. Any omitted field is chosen by the backend. */
export interface BinOptions {
  height_units?: number;
  magnets?: boolean;
  stacking_lip?: boolean;
  cutout_depth?: number;
  clearance?: number;
  cutout_chamfer?: number;
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    ...init,
    headers: { 'content-type': 'application/json', ...(init?.headers ?? {}) },
  });
  if (!res.ok) {
    let message = `${res.status} ${res.statusText}`;
    try {
      const body = (await res.json()) as { error?: string };
      if (body.error) message = body.error;
    } catch {
      // not JSON: keep the status line
    }
    throw new Error(message);
  }
  return (await res.json()) as T;
}

function query(opts: BinOptions): string {
  const p = new URLSearchParams();
  for (const [k, v] of Object.entries(opts)) {
    if (v !== undefined && v !== null) p.set(k, String(v));
  }
  const s = p.toString();
  return s === '' ? '' : `?${s}`;
}

function info(res: Response): BinInfo {
  const num = (name: string) => Number(res.headers.get(name) ?? '0');
  return {
    volume: num('x-sporvaerk-volume-mm3'),
    triangles: num('x-sporvaerk-triangles'),
    watertight: (res.headers.get('x-sporvaerk-watertight') ?? 'false') === 'true',
    grid: res.headers.get('x-sporvaerk-grid'),
    rotations: res.headers.get('x-sporvaerk-rotations'),
  };
}

/** POST an endpoint that answers with a binary STL and its headers, and keep the blob. */
async function stl(path: string, body?: unknown): Promise<BinResult> {
  const res = await fetch(path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!res.ok) {
    let message = `${res.status} ${res.statusText}`;
    try {
      const b = (await res.json()) as { error?: string };
      if (b.error) message = b.error;
    } catch {
      // not JSON: keep the status line
    }
    throw new Error(message);
  }
  const blob = await res.blob();
  return { ...info(res), url: URL.createObjectURL(blob) };
}

export function listTools(): Promise<Tool[]> {
  return request<Tool[]>('/api/tools');
}

export function createTool(
  name: string,
  thicknessMm: number | null,
  outline: Point[] = [],
  smoothed = true,
): Promise<Tool> {
  return request<Tool>('/api/tools', {
    method: 'POST',
    body: JSON.stringify({ name, thickness_mm: thicknessMm, outline, smoothed }),
  });
}

export function setOutline(id: number, outline: Point[]): Promise<Tool> {
  return request<Tool>(`/api/tools/${id}/outline`, {
    method: 'POST',
    body: JSON.stringify({ outline }),
  });
}

export function setThicknessProfile(
  id: number,
  stations: Station[],
  stepMm: number,
): Promise<ProfileResponse> {
  return request<ProfileResponse>(`/api/tools/${id}/thickness-profile`, {
    method: 'POST',
    body: JSON.stringify({ stations, step_mm: stepMm }),
  });
}

/** Build the bin for one stored tool: the grid is auto-sized by the backend. */
export function generateBinForTool(id: number, opts: BinOptions = {}): Promise<BinResult> {
  return stl(`/api/tools/${id}/bin${query(opts)}`);
}

/** Nest several stored tools into one bin. */
export function nestBins(
  toolIds: number[],
  opts: BinOptions & { grid_x?: number; grid_y?: number } = {},
): Promise<BinResult> {
  return stl('/api/bins/nest', { tool_ids: toolIds, ...opts });
}
