#!/usr/bin/env python3
"""Sign in to Telegram for telegram-mcp and store the session string in a secrets.toml.

Run it with telegram-mcp's own Python, which has Telethon:

    "$(uv tool dir)/telegram-mcp/bin/python" -I scripts/telegram_session.py --secrets PATH [--phone]

PATH (or the SENTINELA_SECRETS_TOML environment variable) names a TOML file whose [telegram]
section already holds TELEGRAM_API_ID and TELEGRAM_API_HASH from https://my.telegram.org/apps.
The session string never reaches the screen: it goes into [telegram] TELEGRAM_SESSION_STRING.
If the folder of that file has scripts/secrets.py, the script then runs "scripts/secrets.py local"
there to hand the new value on. QR login is the default. Two-step verification asks for the cloud
password with hidden input.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

NAME = "TELEGRAM_SESSION_STRING"
SECTION = "telegram"


def store(path: Path, value: str) -> None:
    """Put NAME = "value" into [telegram], replacing an old line, without touching anything else."""
    lines = path.read_text().splitlines(keepends=True)
    header = next((i for i, line in enumerate(lines) if line.strip() == f"[{SECTION}]"), None)
    if header is None:
        sys.exit(f"{path} has no [{SECTION}] section")
    end = next((i for i in range(header + 1, len(lines)) if lines[i].lstrip().startswith("[")), len(lines))
    entry = f'{NAME} = "{value}"\n'
    existing = [i for i in range(header + 1, end) if re.match(rf"\s*{NAME}\s*=", lines[i])]
    if existing:
        lines[existing[0]] = entry
    else:
        last = max((i for i in range(header + 1, end) if lines[i].strip()), default=header)
        if not lines[last].endswith("\n"):
            lines[last] += "\n"
        lines.insert(last + 1, entry)
    text = "".join(lines)
    if tomllib.loads(text)[SECTION][NAME] != value:
        sys.exit("The edited secrets.toml does not read back the new value: left the file as it was")
    temporary = path.with_name(path.name + ".tmp")
    temporary.write_text(text)
    temporary.chmod(path.stat().st_mode & 0o777)
    temporary.replace(path)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--phone", action="store_true", help="sign in by phone number and code instead of a QR code")
    parser.add_argument("--secrets", type=Path, default=os.environ.get("SENTINELA_SECRETS_TOML"),
                        help="the secrets.toml to write to (default: $SENTINELA_SECRETS_TOML)")
    args = parser.parse_args()
    if args.secrets is None:
        parser.error("name the secrets file with --secrets or SENTINELA_SECRETS_TOML")

    secrets_path = Path(args.secrets).expanduser().resolve()
    telegram = tomllib.loads(secrets_path.read_text()).get(SECTION, {})
    if not telegram.get("TELEGRAM_API_ID") or not telegram.get("TELEGRAM_API_HASH"):
        sys.exit(f"[{SECTION}] in {secrets_path} needs TELEGRAM_API_ID and TELEGRAM_API_HASH")
    os.environ.setdefault("TELEGRAM_DEVICE_MODEL", "Claude Code (sentinela)")

    # The pinned telegram-mcp's own login code: QR with 2FA, or phone and code.
    from telegram_mcp.client_identity import client_identity_kwargs
    from telegram_mcp.install_guard import assert_safe_distribution
    from session_string_generator import _phone_login, _qr_login
    from telethon.sessions import StringSession
    from telethon.sync import TelegramClient

    assert_safe_distribution()
    client = TelegramClient(StringSession(), int(telegram["TELEGRAM_API_ID"]), telegram["TELEGRAM_API_HASH"],
                            **client_identity_kwargs())
    client.connect()
    try:
        try:
            (_phone_login if args.phone else _qr_login)(client)
        except EOFError:
            sys.exit("This step needs keyboard input (the cloud password or a code): run the same command "
                     "in a regular terminal window")
        if client.get_me() is None:
            sys.exit("Telegram did not authorize the session: nothing saved")
        store(secrets_path, StringSession.save(client.session))
    finally:
        client.disconnect()

    print(f"\nSigned in. {NAME} is in {secrets_path} (value not shown).")
    if (secrets_path.parent / "scripts/secrets.py").is_file():
        subprocess.run([sys.executable, "-I", "scripts/secrets.py", "local"], cwd=secrets_path.parent, check=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
