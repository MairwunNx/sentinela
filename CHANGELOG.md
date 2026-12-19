# Changelog

Each release takes its notes from its section here.

## 0.1.0

- 🩺 **`GET /health`** answers with the status and the version, and every other path serves the web app built into the binary.
- 🐳 **One image.** The `Dockerfile` builds the web app and the server in stages, runs as an unprivileged user with FFmpeg on board, and checks `/health` by itself.
- 🔐 **A tunnel home without open ports.** `deploy/compose.yaml` runs WireGuard and go2rtc in one network namespace on your server: your router dials in, and only these two see your home network. You list your cameras once, in `CAMERAS`: the tunnel lets exactly them through, go2rtc opens a main stream and a substream for each, and a camera that is off fails only its own streams.
- ✅ **CI on every push and pull request.** GitHub Actions checks formatting, runs Clippy with warnings as errors, builds the server and the web app, type-checks the web app, then builds the image and waits for `/health` to answer.
- ⚙️ **One settings file.** `sentinela.toml` holds every setting, with `${…}` references to the environment as in docker compose, profiles for each place you run it, and `SENTINELA__<PATH>` to override any key. Cameras are a list of any length, each on or off and turning or fixed, with a ready Tapo profile or a full RTSP URL, the video goes to an S3-compatible bucket such as Cloudflare R2, and Telegram takes several users by ID or username. A typo stops the start with the field's path, `sentinela config check` shows every value and where it comes from with secrets masked, and `sentinela config schema` gives your editor the JSON Schema.
- 🛡️ **The guard's core.** Five modes, `DISARMED`, `ARMING`, `ARMED`, `ENTRY_DELAY`, and `ALARM`, with an exit delay to leave, an entry delay in the zones by your door, and a pause for notifications. The mode lives in SQLite and survives a restart or an update, a delay that ran out while the service was down ends at start, and every change lands in a journal with who made it. Any source of events plugs in without touching the state machine, `GET /metrics` on a port of its own feeds Prometheus, and `SIGTERM` stops the service cleanly in well under a second. The public `/health` never tells the mode.
- 🤖 **Telegram sign-in for agents.** `scripts/telegram_session.py` signs you in to Telegram for telegram-mcp by QR code or phone and writes the session string straight into your `secrets.toml`, never to the screen.
