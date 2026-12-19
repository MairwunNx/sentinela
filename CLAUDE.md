# Sentinela: notes for AI agents

Sentinela is a home security service for ordinary RTSP cameras. While the home is armed it pulls the streams through go2rtc, keeps a ring buffer of recordings, detects motion, sound, and people, and alerts the owner through Telegram and other channels. One Rust binary serves the API and the web app, which works as a site and as a Telegram Mini App. README.md sells it, and the [GitHub wiki](https://github.com/MairwunNx/sentinela/wiki) explains it for humans.

CLAUDE.local.md sits next to this file outside git. It holds what must never reach this public repository: the owner's city and trip dates, home network addresses, Telegram IDs, and the paths to the infrastructure, the router, and the wiki checkouts. Read it too.

Tracked files name these private places by placeholder: `<server>` for the server, `<infra>` for the infrastructure checkout (so `<infra>/secrets.toml`), `<router-notes>` for the router notes, `<wiki>` for the wiki checkout. “The home router” and “neighbouring services” stand for concrete hardware and services. CLAUDE.local.md maps each one to the real name or path.

## Talking to the owner

- Reply in Russian, address the owner as «вы». Quotes «ёлочки», nested „лапки“, an em dash with spaces « — ».
- Code, comments, commit messages, CHANGELOG.md, README.md, and the wiki are in English: curly quotes “…”, apostrophes as in don't, an en dash with spaces (“text – text”), never an em dash glued to the words or a hyphen as a dash. No semicolon between clauses: a full stop, a comma, or a colon instead.
- Backlog records (tasks, docs, decisions) are in Russian, with the same typography.
- No clichés: crucial, robust, seamless, leverage, delve, and their kin.

## Layout

| Path | What it holds |
|---|---|
| `src/app/` | The composition root: `container.rs` builds every action, `routes.rs` maps the routes, `mod.rs` starts the server and stops it on SIGTERM |
| `src/features/<name>/` | One scenario each: `action.rs` (the business step), `api.rs` (the thin handler), `db/` for its own queries. `health` is the first |
| `src/entities/<name>/` | Domain data: the model, its schema, and the DAL of its own table |
| `src/shared/infra/` | The config, the logger, and the ports: cameras, go2rtc, notification channels, detectors |
| `src/shared/lib/` | Helpers that know no domain term, and the shared errors |
| `src/shared/api/` | HTTP primitives: `web.rs` serves the embedded web app for every path no route takes |
| `web/` | The web app: Svelte 5, Vite, and TypeScript on Bun. `bun run build` writes `web/dist/`, which a release binary embeds |
| `backlog/` | Tasks, docs, milestones, and project decisions in Backlog.md |
| `Dockerfile` | The image: the web app, then the server, then Debian slim with FFmpeg, an unprivileged user, and a health check |

## Rules

- The backend follows Feature-Action Architecture: load the `faa` skill before you write, change, or review its code. Run the `faa-review` skill before you commit backend code.
- Work goes through Backlog.md: claim the task, write the plan, keep notes and modified files current, check only the criteria you proved, then write the final summary. Change records through the `backlog` CLI only.
- Project-wide decisions live in `backlog/decisions` (`backlog decision list`). Research findings go to doc-2. Read the decisions a task links before you start it.
- No unit tests. Prove a change by running it: `cargo run` and curl, a browser, a real camera.
- Commits are small, one change each, one line, an English imperative: “Add the Dockerfile”. CHANGELOG.md (the section of the coming version) and the task's file in `backlog/` go into the same commit as the code they describe. Fix what you find on the way in a separate commit.
- Before a commit that touches Rust: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`. When `web/` changed: `bun run check` in `web/`.
- Secrets live only in the infrastructure repository's `secrets.toml` (its path is in CLAUDE.local.md). Read them in code that never prints a value, and never put one into this repository, a log, a commit, or a reply.
- This repository is public. Nothing about the owner's home or infrastructure goes into a tracked file: no addresses, IDs, city, dates, or sibling paths. That goes to CLAUDE.local.md.
- README.md and README.RU.md only sell the product. Documentation lives in the GitHub wiki, a separate git repository. A task that changes behaviour, configuration, or installation updates the wiki page in the same push as the code.
- Versions are pinned to exact, current stable releases, checked at the source: crates with `=`, npm packages without ranges, Docker images by exact tag.
- Cameras, the router, and the server are checked live, never from memory. Writing to the router, restarting a stack, and anything the infrastructure's “Ask me first” lists need the owner's go-ahead.

## Running it

```sh
cd web && bun install && bun run build && cd ..
cargo run                       # http://localhost:8080, SENTINELA_PORT changes the port
curl localhost:8080/health      # {"status":"ok","version":"0.1.0"}
cargo run -- config check       # every setting and where it comes from (sentinela.example.toml, the wiki's Configuration)
scripts/db-smoke.sh target/debug/sentinela 'sqlite3 -tabs "$SMOKE_DATA/sentinela.db"'   # the core on a database (the wiki's Database)
curl -X POST localhost:8080/local/arm   # /local/… answers only the machine itself: mode, arm, disarm, pause, events, triggers
cd web && bun run dev           # Vite on :5173, the API proxied to :8080
docker build -t sentinela .
```

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 2.0.0 -->
<h2>Backlog.md</h2>
<p>This project uses Backlog.md for tasks (plans, acceptance criteria, Q&amp;A), drafts, milestones, docs and project decisions.</p>
<ul>
<li><code>backlog agent-instructions</code> — Start here for Backlog work.</li>
<li><code>backlog &lt;command&gt; --help</code> — Commands and options (record changes via CLI only).</li>
</ul>
<!-- BACKLOG.MD GUIDELINES END -->
