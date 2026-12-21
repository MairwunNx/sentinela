// The archive's player: an HLS playlist of a camera's recording from the service. hls.js plays it through
// MediaSource where the browser has one, and Safari, an iPhone included, plays HLS by itself.

import type Hls from "hls.js/light";

/** How long a playlist covers from the chosen moment: the service takes up to 6 hours. */
const SPAN_MS = 6 * 3_600_000;

export type Player = {
  /** The moment of the recording on screen, in milliseconds since the Unix epoch, or null before it plays. */
  at: () => number | null;
  /** Jumps to a moment within what the playlist covers: false when it has to load another. */
  seek: (at: number) => boolean;
  stop: () => void;
};

/** Plays `camera`'s recording from `from` in `video`. */
export async function playArchive(
  video: HTMLVideoElement,
  camera: string,
  stream: "sub" | "main",
  from: number,
  onError: (reason: string) => void,
): Promise<Player> {
  const to = Math.min(from + SPAN_MS, Date.now());
  const url = `/api/cameras/${encodeURIComponent(camera)}/archive.m3u8?from=${from}&to=${to}&stream=${stream}`;
  const { default: HlsClass } = await import("hls.js/light");
  if (HlsClass.isSupported()) {
    const hls: Hls = new HlsClass({ maxBufferLength: 30, backBufferLength: 60 });
    hls.on(HlsClass.Events.ERROR, (_event, data) => {
      if (data.fatal) onError(data.response?.code === 404 ? "404" : data.details);
    });
    hls.loadSource(url);
    hls.attachMedia(video);
    hls.once(HlsClass.Events.MANIFEST_PARSED, () => void video.play().catch(() => {}));
    return {
      at: () => hls.playingDate?.getTime() ?? null,
      seek: (at) => {
        const fragments = hls.levels[0]?.details?.fragments ?? [];
        const fragment = fragments.find((one) => one.programDateTime !== null && one.programDateTime <= at && at < one.programDateTime + one.duration * 1000);
        if (!fragment || fragment.programDateTime === null) return false;
        video.currentTime = fragment.start + (at - fragment.programDateTime) / 1000;
        return true;
      },
      stop: () => {
        hls.destroy();
        video.removeAttribute("src");
        video.load();
      },
    };
  }
  if (video.canPlayType("application/vnd.apple.mpegurl")) {
    const onFailure = () => onError(video.error?.message || "HLS");
    video.addEventListener("error", onFailure);
    video.src = url;
    void video.play().catch(() => {});
    const start = () => (video as HTMLVideoElement & { getStartDate?: () => Date }).getStartDate?.().getTime() ?? NaN;
    return {
      at: () => {
        const begun = start();
        return Number.isFinite(begun) ? begun + video.currentTime * 1000 : null;
      },
      seek: () => false,
      stop: () => {
        video.removeEventListener("error", onFailure);
        video.removeAttribute("src");
        video.load();
      },
    };
  }
  onError("HLS");
  return { at: () => null, seek: () => false, stop: () => {} };
}
