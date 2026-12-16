# Host the Discord bot separately from Pavlov

For Yoke or another host with SFTP access only, see [the SFTP setup](YOKE.md).

This example connects one remote Pavlov instance to the standard `pavlov-bot.service`. SSH
forwards RCON to a loopback port on the bot host. SSHFS mounts the Pavlov install so faction
rosters, menu roles, player saves, and logs use the game server's files.

## Set up SSH on the bot host

Install the bot using [INSTALL.md](../../INSTALL.md) through the build step. Leave the bot
service stopped during setup. Install the extra packages on the bot host.

```bash
sudo apt-get install openssh-client sshfs
```

The example units and the standard bot service run as root on the bot host. Create a dedicated
SSH key for this deployment. Install its public key on a game-host account with SFTP access
and permission to read the install and write the game files the bot manages. Allow local TCP
forwarding to the RCON endpoint for that account. Store the private key on the bot host.
Configure this alias in the bot host's `/root/.ssh/config`, replacing the host and account.
Use the game host's verified SSH host key in `/root/.ssh/known_hosts`.

```sshconfig
Host pavlov-game
    HostName game.example.net
    User pavlov
    IdentityFile /root/.ssh/pavlov-game
    IdentitiesOnly yes
    BatchMode yes
    StrictHostKeyChecking yes
    ServerAliveInterval 15
    ServerAliveCountMax 3
    ConnectTimeout 10
```

Confirm unattended authentication with `sudo sftp -b /dev/null pavlov-game`.

## Configure the services and bot

On the bot host, create `/etc/pavlov-remote.env` with these values. Replace the path with
the remote Pavlov installation and the last port with the port in its `RconSettings.txt`.

```ini
RCON_FORWARD=127.0.0.1:19100:127.0.0.1:9100
PAVLOV_SSH_SOURCE=pavlov-game:/home/steam/pavlovserver
```

Set these in the bot's `.env`. Keep the actual RCON password in `RCON_PASSWORD_1`, and
keep the SQLite database and the rest of the bot's state on the bot host.

```ini
RCON_HOST_1=127.0.0.1
RCON_PORT_1=19100
PAVLOV_BASE_1=/mnt/pavlov-game
MODSAVE_PATH=/mnt/pavlov-game/Pavlov/Saved/ModSave
FACTION_ROLES_PATH=/mnt/pavlov-game/Pavlov/Saved/ModSave/ServerRoles
UFW_BLOCK=0
```

Replace any old Pavlov paths in `PAVLOV_BASES`, `PAVLOV_LOGS`, `STATS_LOGS`, and
`BLACKLIST_PATH` or clear those overrides to use the defaults. Leave `PAVLOV_UNITS` unset
and disable host-only commands such as `firewall`, `provisionserver`, and `deleteserver`
through `COMMANDS_DISABLED`. Run systemd restarts and firewall changes on the game host.

From the project directory on the bot host, install the standard bot unit if it is missing
(`sudo install -m 644 rust/deploy/pavlov-bot.service /etc/systemd/system/`), then add its
SSH dependencies.

```bash
sudo install -m 644 rust/deploy/pavlov-rcon-tunnel.service rust/deploy/pavlov-game-files.service /etc/systemd/system/
sudo install -D -m 644 rust/deploy/remote.conf /etc/systemd/system/pavlov-bot.service.d/remote.conf
sudo systemctl daemon-reload
sudo systemctl start pavlov-rcon-tunnel.service pavlov-game-files.service
sudo systemctl is-active pavlov-rcon-tunnel.service pavlov-game-files.service
sudo mountpoint /mnt/pavlov-game
sudo ls /mnt/pavlov-game/Pavlov/Saved/ModSave/ServerRoles
```

If migrating an existing bot, stop it on the old host before starting this instance with
the same Discord token. Start the new service with `sudo systemctl enable --now pavlov-bot`.
Use `/signal-check` in Discord to verify RCON, and verify a test roster change in the game
host's `ServerRoles` directory.

The SSH tunnel retries after it exits. SSHFS reconnects after an SSH connection drops.
If the mount service itself exits, systemd stops the bot. If a disconnected mount remains,
unmount it with `sudo umount /mnt/pavlov-game`. After fixing the mount, start `pavlov-bot`
again to bring up its dependencies.
