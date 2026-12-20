// Inside Telegram the web app is a Mini App: it takes Telegram's colours, fills the screen, and tells Telegram
// it is ready. In a browser none of this runs.

import { init, isTMA, miniApp, themeParams, viewport } from "@tma.js/sdk";

/** Inside Telegram: the Mini App takes the whole screen of the phone, or gives it back. Elsewhere it does nothing. */
export function telegramFullscreen(on: boolean): void {
  if (!document.documentElement.classList.contains("telegram")) return;
  try {
    const result = on ? viewport.requestFullscreen.ifAvailable() : viewport.exitFullscreen.ifAvailable();
    if (result.ok) void Promise.resolve(result.data).catch(() => {});
  } catch (error) {
    console.warn("Telegram's full screen failed", error);
  }
}

export function startTelegram(): boolean {
  if (!isTMA()) return false;
  try {
    init();
    themeParams.mount.ifAvailable();
    themeParams.bindCssVars.ifAvailable();
    miniApp.mount.ifAvailable();
    miniApp.bindCssVars.ifAvailable();
    miniApp.ready.ifAvailable();
    const mounting = viewport.mount.ifAvailable();
    if (mounting.ok) void mounting.data.then(() => viewport.expand.ifAvailable()).catch(() => {});
    document.documentElement.classList.add("telegram");
    return true;
  } catch (error) {
    console.warn("Telegram's Mini App SDK failed", error);
    return false;
  }
}
