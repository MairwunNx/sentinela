// What every part of the page reads: the person, the mode, the link, and the one message on screen.

import { api, ApiError, type Camera, type Me, type Mode, type Status } from "./api";
import { i18n, t } from "./i18n.svelte";

export const app = $state<{
  me: Me | null;
  mode: Mode | null;
  status: Status | null;
  cameras: Camera[];
  now: number;
  notice: { text: string; error: boolean } | null;
}>({ me: null, mode: null, status: null, cameras: [], now: Date.now(), notice: null });

let noticeTimer: ReturnType<typeof setTimeout> | undefined;

export function notify(text: string, error = false): void {
  app.notice = { text, error };
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => (app.notice = null), error ? 8000 : 3000);
}

/** The reason of a failure, in the reader's language when the service gave it in every language. */
export function reason(error: unknown): string {
  if (error instanceof ApiError) return error.in(i18n.language);
  return error instanceof Error ? error.message : String(error);
}

export function failed(error: unknown): void {
  notify(t("failed", { reason: reason(error) }), true);
}

export async function refreshMode(): Promise<void> {
  app.mode = await api<Mode>("/api/mode");
}

export async function refreshStatus(): Promise<void> {
  app.status = await api<Status>("/api/status");
}

export function isAdmin(): boolean {
  return app.me?.role === "admin";
}
