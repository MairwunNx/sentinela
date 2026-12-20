// Live video over the service's WebSocket: go2rtc's MSE, fragments of MP4 fed to a MediaSource. Safari on the
// iPhone has only ManagedMediaSource, which works the same way here.

type MediaSourceClass = typeof MediaSource;

// go2rtc picks from these: H.264 and H.265 for the picture, AAC or FLAC for the sound. A Tapo sends G.711, which
// go2rtc wraps as FLAC when the browser takes it.
const CODECS = ["avc1.640029", "avc1.64002A", "avc1.640033", "hvc1.1.6.L153.B0", "mp4a.40.2", "mp4a.40.5", "flac", "opus"];

/** How far behind live the picture may fall before it jumps ahead, in seconds. */
const MAX_LAG = 2;
/** How much played video the buffer keeps, in seconds. */
const KEEP = 10;

function mediaSourceClass(): MediaSourceClass | null {
  const managed = (globalThis as { ManagedMediaSource?: MediaSourceClass }).ManagedMediaSource;
  return managed ?? globalThis.MediaSource ?? null;
}

export function canPlayLive(): boolean {
  return mediaSourceClass() !== null;
}

export type LiveState = "connecting" | "playing" | "failed";

/** Plays the camera in `video` until the returned function stops it. */
export function playLive(video: HTMLVideoElement, url: string, onState: (state: LiveState, reason?: string) => void): () => void {
  const Source = mediaSourceClass();
  if (!Source) {
    onState("failed", "MediaSource");
    return () => {};
  }
  const source = new Source();
  const managed = Source !== globalThis.MediaSource;
  let objectUrl: string | null = null;
  if (managed) {
    // ManagedMediaSource plays only with remote playback off, through srcObject.
    video.disableRemotePlayback = true;
    video.srcObject = source as unknown as MediaStream;
  } else {
    objectUrl = URL.createObjectURL(source);
    video.src = objectUrl;
  }
  onState("connecting");

  const protocol = location.protocol === "https:" ? "wss:" : "ws:";
  const socket = new WebSocket(`${protocol}//${location.host}${url}`);
  socket.binaryType = "arraybuffer";
  let buffer: SourceBuffer | null = null;
  const queue: ArrayBuffer[] = [];
  let stopped = false;
  let playing = false;

  const fail = (reason: string) => {
    if (stopped) return;
    onState("failed", reason);
    stop();
  };

  const feed = () => {
    if (!buffer || buffer.updating || queue.length === 0) return;
    try {
      buffer.appendBuffer(queue.shift()!);
    } catch (error) {
      if (error instanceof DOMException && error.name === "QuotaExceededError") {
        queue.length = 0;
        return;
      }
      fail(String(error));
    }
  };

  const trim = () => {
    if (!buffer || buffer.updating || buffer.buffered.length === 0) return;
    const end = buffer.buffered.end(buffer.buffered.length - 1);
    if (end - video.currentTime > MAX_LAG) video.currentTime = end - 0.5;
    const start = buffer.buffered.start(0);
    if (video.currentTime - start > KEEP * 2) {
      buffer.remove(start, video.currentTime - KEEP);
      return;
    }
    if (!playing && video.readyState >= 2) {
      playing = true;
      onState("playing");
      video.play().catch(() => {});
    }
  };

  const ask = () => {
    const supported = CODECS.filter((codec) => Source.isTypeSupported(`video/mp4; codecs="${codec}"`));
    socket.send(JSON.stringify({ type: "mse", value: supported.join(",") }));
  };

  source.addEventListener("sourceopen", () => {
    if (socket.readyState === WebSocket.OPEN) ask();
    else socket.addEventListener("open", ask, { once: true });
  });

  socket.addEventListener("message", (message) => {
    if (typeof message.data === "string") {
      const reply = JSON.parse(message.data) as { type: string; value: string };
      if (reply.type === "mse" && !buffer) {
        try {
          buffer = source.addSourceBuffer(reply.value);
          buffer.mode = "segments";
          buffer.addEventListener("updateend", () => {
            trim();
            feed();
          });
        } catch (error) {
          fail(String(error));
        }
      } else if (reply.type === "error") {
        fail(reply.value);
      }
      return;
    }
    queue.push(message.data as ArrayBuffer);
    feed();
  });
  socket.addEventListener("close", (event) => {
    if (!stopped) fail(event.reason || `closed (${event.code})`);
  });
  socket.addEventListener("error", () => fail("WebSocket"));

  function stop() {
    if (stopped) return;
    stopped = true;
    socket.close();
    video.pause();
    video.removeAttribute("src");
    video.srcObject = null;
    if (objectUrl) URL.revokeObjectURL(objectUrl);
  }
  return stop;
}
