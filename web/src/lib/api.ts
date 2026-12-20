// The API of the service: same origin, the session in an HttpOnly cookie, and the CSRF token of /api/me on every
// change.

export type Language = "en" | "es" | "ru";
export type Role = "admin" | "viewer";

export type Me = {
  user_id: number;
  username: string | null;
  role: Role;
  expires_at: number;
  csrf: string;
  language: Language;
  language_source: "chosen" | "config";
  browser_sign_in: boolean;
};

export type ModeName = "DISARMED" | "ARMING" | "ARMED" | "ENTRY_DELAY" | "ALARM";

export type Mode = {
  mode: ModeName;
  since: number;
  deadline: number | null;
  pause_until: number | null;
  trigger: string | null;
};

export type Camera = { name: string; enabled: boolean; zones: string[]; ptz: boolean; has_substream: boolean };

export type CameraLink = {
  name: string;
  rtsp_up: boolean | null;
  frame_age_s: number | null;
  sound_age_s: number | null;
  lost_since: number | null;
};

export type Status = {
  cameras: CameraLink[];
  router: { up: boolean | null; round_trip_ms: number | null; lost_since: number | null } | null;
  home_lost_since: number | null;
  streaming: boolean;
  storage: {
    stored_bytes: number | null;
    queued_bytes: number | null;
    bucket_up: boolean | null;
    budget_bytes: number;
    queue_limit_bytes: number;
    measured_at: number | null;
  };
};

export type Trigger = "person" | "motion" | "sound" | "contact";
export type Triggers = { triggers: Trigger[]; source: "saved" | "config" };

export type IncidentClip = {
  camera: string;
  stream: string;
  from: number;
  to: number;
};

/** A still the incident kept: the picture of an alert, or a frame around the people found. */
export type IncidentStill = {
  id: number;
  camera: string;
  at: number;
};

export type Incident = {
  id: number;
  kind: "sound" | "intrusion";
  opened_at: number;
  last_at: number;
  closed_at: number | null;
  severity: string;
  status: string;
  summary: string | null;
  cameras: string[];
  clips: IncidentClip[];
  stills: IncidentStill[];
  acked_at: number | null;
  acked_by: string | null;
  disarmed_at: number | null;
  disarmed_by: string | null;
};

export type CalibrationCamera = {
  camera: string;
  threshold_db: number;
  source: "saved" | "config";
  last: {
    started_at: number;
    minutes: number;
    finished_at: number | null;
    windows: number;
    background_db: number | null;
    p95_db: number | null;
    p99_db: number | null;
    peak_db: number | null;
    suggested_db: number | null;
    error: string | null;
  } | null;
};

export type Calibration = { running_until: number | null; cameras: CalibrationCamera[] };

/** A refusal of the service: the English text, and every language when a person is meant to read it. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    message: string,
    readonly texts: Record<Language, string> | null,
  ) {
    super(message);
  }

  in(language: Language): string {
    return this.texts?.[language] ?? this.message;
  }
}

let csrf = "";

export function useCsrf(token: string): void {
  csrf = token;
}

export async function api<T>(path: string, init: { method?: string; body?: unknown } = {}): Promise<T> {
  const method = init.method ?? "GET";
  const headers: Record<string, string> = {};
  if (method !== "GET") headers["x-csrf-token"] = csrf;
  if (init.body !== undefined) headers["content-type"] = "application/json";
  const response = await fetch(path, {
    method,
    headers,
    credentials: "same-origin",
    body: init.body === undefined ? undefined : JSON.stringify(init.body),
  });
  if (response.status === 401) {
    // The session ended: the site gives the sign-in page now.
    location.reload();
    throw new ApiError(401, "sign in again", null);
  }
  const text = await response.text();
  const body = text ? safeJson(text) : null;
  if (!response.ok) {
    const error = body && typeof body === "object" && "error" in body ? String(body.error) : text || String(response.status);
    const texts = body && typeof body === "object" && "texts" in body ? (body.texts as Record<Language, string>) : null;
    throw new ApiError(response.status, error, texts);
  }
  return body as T;
}

function safeJson(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return text;
  }
}
