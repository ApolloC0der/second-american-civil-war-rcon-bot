# Run the Discord bot with Yoke SFTP

Run the bot on your own Ubuntu or Debian server. The Yoke mount uses the SFTP subsystem
for file access and works without a shell account on the game server. Use [INSTALL.md](../../INSTALL.md)
to prepare the bot host and Discord application. The commands below assume the project
is in `/root/pavlov-bot` and use the standard root-owned bot service.

## Configure SFTP on the bot host

Run these commands in a root shell on the **bot host**.

```bash
apt-get install openssh-client sshfs python3
install -d -m 700 /etc/pavlov-yoke
test -e /etc/pavlov-yoke/sftp-password || install -m 600 /dev/null /etc/pavlov-yoke/sftp-password
nano /etc/pavlov-yoke/sftp-password
```

Put the SFTP password on the first line of `sftp-password`. Enter it in the editor on
the bot host. Use the host, port, and username shown in the panel to create
`/etc/pavlov-yoke/ssh_config`.

```sshconfig
Host pavlov-yoke
    HostName SFTP_HOST_FROM_YOKE
    Port SFTP_PORT_FROM_YOKE
    User SFTP_USERNAME_FROM_YOKE
    UserKnownHostsFile /etc/pavlov-yoke/known_hosts
    StrictHostKeyChecking yes
    ConnectTimeout 10
    ServerAliveInterval 15
    ServerAliveCountMax 3
```

Use this command for the first interactive connection. Compare the displayed host-key
fingerprint with one confirmed by Yoke before accepting it. Run `pwd` and `ls` inside
SFTP to find the directory containing `Pavlov`.

```bash
sftp -F /etc/pavlov-yoke/ssh_config -o StrictHostKeyChecking=ask pavlov-yoke
```

Create `/etc/pavlov-yoke/mount.env` and set the path from SFTP. If `/Pavlov` is
visible directly under the SFTP root, use this value. Otherwise, set the absolute
SFTP path of the directory containing `Pavlov`.

```ini
YOKE_SFTP_ROOT=/
```

## Mount and verify roster writes

From `/root/pavlov-bot`, install the mount unit and select the Yoke drop-in. If you
previously installed the SSH tunnel setup, stop the bot first and save the old
`/etc/systemd/system/pavlov-bot.service.d/remote.conf` outside the drop-in directory
so only the Yoke dependencies apply. If the standard bot unit already exists, keep it.

```bash
test -e /etc/systemd/system/pavlov-bot.service || install -m 644 rust/deploy/pavlov-bot.service /etc/systemd/system/
install -m 644 rust/deploy/pavlov-yoke-files.service /etc/systemd/system/
install -D -m 644 rust/deploy/yoke.conf /etc/systemd/system/pavlov-bot.service.d/yoke.conf
systemctl daemon-reload
systemctl start pavlov-yoke-files
systemctl is-active pavlov-yoke-files
mountpoint /mnt/pavlov-yoke
```

The bot replaces roster files by renaming a temporary file over the previous one.
Some SFTP servers allow uploads but refuse that replacement. Run this probe as root
while the mount is active. It uses temporary files and leaves the existing rosters alone.

```bash
python3 - <<'PY'
import os
import subprocess
import tempfile
from pathlib import Path

mount = Path("/mnt/pavlov-yoke")
subprocess.run(["mountpoint", "-q", str(mount)], check=True)
rosters = mount / "Pavlov/Saved/ModSave/ServerRoles"
with tempfile.TemporaryDirectory(prefix=".bot-write-check-", dir=rosters) as directory:
    target = Path(directory) / "target.tmp"
    replacement = Path(directory) / "replacement.tmp"
    target.write_text("old", encoding="utf-8")
    with replacement.open("w", encoding="utf-8") as handle:
        handle.write("new")
        handle.flush()
        os.fsync(handle.fileno())
    replacement.chmod(0o644)
    replacement.replace(target)
    if target.read_text(encoding="utf-8") != "new":
        raise SystemExit("Roster write check failed")
print("Roster write check passed")
PY
```

If the probe fails, diagnose the error with Yoke before using faction commands to
write rosters. For mount issues, use `journalctl -u pavlov-yoke-files -n 50 --no-pager`.

## Point the bot at the mount

Set these paths in the bot's `.env`. Keep its Discord token and SQLite data on
the bot host.

```ini
PAVLOV_BASE_1=/mnt/pavlov-yoke
MODSAVE_PATH=/mnt/pavlov-yoke/Pavlov/Saved/ModSave
FACTION_ROLES_PATH=/mnt/pavlov-yoke/Pavlov/Saved/ModSave/ServerRoles
PAVLOV_UNITS=
UFW_BLOCK=0
```

Clear or update old local paths in `PAVLOV_BASES`, `PAVLOV_LOGS`, `STATS_LOGS`,
and `BLACKLIST_PATH`. Add `firewall,provisionserver,deleteserver` to
`COMMANDS_DISABLED` so those commands are unavailable on the bot host.

If Yoke provides an externally reachable Pavlov RCON endpoint, set
`RCON_HOST_1`, `RCON_PORT_1`, and `RCON_PASSWORD_1` to those values. If you only
have SFTP, leave the RCON entries unset. The bot can start without RCON.
Live functions such as kicks and the online roster require a separate RCON connection.

```bash
bash scripts/deploy-rust.sh --install-rust
systemctl enable --now pavlov-bot
journalctl -u pavlov-bot -n 50 --no-pager
```

If migrating the same Discord bot, stop the old instance before starting the new one.
In Discord, check a test promotion and verify the corresponding change in the Yoke
file manager. If the mount unit stops, systemd also stops the bot. Once the mount
issue is resolved, start `pavlov-bot` again.
