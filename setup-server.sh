#!/bin/bash
set -euo pipefail

echo "=== Installing Docker ==="
apt-get update
apt-get install -y ca-certificates curl
install -m 0755 -d /etc/apt/keyrings
curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc
chmod a+r /etc/apt/keyrings/docker.asc
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian $(. /etc/os-release && echo "$VERSION_CODENAME") stable" > /etc/apt/sources.list.d/docker.list
apt-get update
apt-get install -y docker-ce docker-ce-cli containerd.io docker-compose-plugin

echo "=== Cloning repo ==="
cd /opt
git clone -b fork-rebase https://github.com/cattte/experienced.git
cd experienced

echo "=== Create .env file ==="
if [ ! -f .env ]; then
    echo "DISCORD_TOKEN=PASTE_YOUR_TOKEN_HERE" > .env
    echo "CONTROL_GUILD=PASTE_YOUR_GUILD_ID_HERE" >> .env
    echo ""
    echo ">>> Edit /opt/experienced/.env with your Discord token and control guild ID <<<"
    echo ">>> Then run: cd /opt/experienced && docker compose up -d <<<"
else
    echo ".env already exists, skipping"
fi

echo ""
echo "=== Done! Next steps: ==="
echo "1. Edit /opt/experienced/.env"
echo "2. cd /opt/experienced"
echo "3. docker compose up -d --build"
echo "4. (first time) docker compose run --rm setcommands"
