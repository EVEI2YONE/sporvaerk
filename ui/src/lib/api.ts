// The HTTP client: the only place this app knows the backend's URLs and JSON shapes.

export interface Station {
  u: number;
  thickness_mm: number;
}

export interface Tool {
  id: number;
  name: string;
  thickness_mm: number | null;
  stations: Station[];
}

export interface ProfileResponse {
  tool: Tool;
  step_mm: number;
  t_max: number;
  depths: number[];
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

export function listTools(): Promise<Tool[]> {
  return request<Tool[]>('/api/tools');
}

export function createTool(name: string, thicknessMm: number | null): Promise<Tool> {
  return request<Tool>('/api/tools', {
    method: 'POST',
    body: JSON.stringify({ name, thickness_mm: thicknessMm }),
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
