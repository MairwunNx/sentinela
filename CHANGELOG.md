# Changelog

Each release takes its notes from its section here.

## 0.1.0

- 🩺 **`GET /health`** answers with the status and the version, and every other path serves the web app built into the binary.
- 🐳 **One image.** The `Dockerfile` builds the web app and the server in stages, runs as an unprivileged user with FFmpeg on board, and checks `/health` by itself.
