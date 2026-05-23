#!/usr/bin/env bash
# ============================================================
# sim-world — Ubuntu 22.04 production setup script
# Run as root or with sudo.
# Usage: sudo bash setup-ubuntu.sh YOUR_DOMAIN
# ============================================================
set -euo pipefail

DOMAIN="${1:-localhost}"
APP_DIR="/opt/sim-world"
DASHBOARD_DIR="/var/www/sim-world/dashboard"
SERVICE_USER="simworld"

echo "==> [1/9] System update"
apt-get update -q && apt-get upgrade -yq

echo "==> [2/9] Install dependencies"
apt-get install -yq \
    curl git build-essential pkg-config libssl-dev \
    nginx certbot python3-certbot-nginx \
    ufw fail2ban sqlite3

echo "==> [3/9] Install Rust"
if ! command -v rustc &>/dev/null; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    source "$HOME/.cargo/env"
fi
rustc --version

echo "==> [4/9] Create service user"
if ! id "$SERVICE_USER" &>/dev/null; then
    useradd -m -s /bin/bash "$SERVICE_USER"
fi

echo "==> [5/9] Build sim-server"
cd "$APP_DIR"
cargo build --release -p sim-server
cp target/release/sim-server /usr/local/bin/sim-server
chmod +x /usr/local/bin/sim-server

echo "==> [6/9] Install dashboard"
mkdir -p "$DASHBOARD_DIR"
cp -r dashboard/* "$DASHBOARD_DIR/"
chown -R www-data:www-data "$DASHBOARD_DIR"

echo "==> [7/9] Configure systemd service"
cat > /etc/systemd/system/sim-world.service << EOF
[Unit]
Description=Sim World Simulation Server
After=network.target

[Service]
User=$SERVICE_USER
WorkingDirectory=$APP_DIR
ExecStart=/usr/local/bin/sim-server
Restart=always
RestartSec=5
Environment=RUST_LOG=sim_server=info

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload
systemctl enable sim-world
systemctl restart sim-world
echo "    sim-world service started"

echo "==> [8/9] Configure Nginx + SSL"
if [ "$DOMAIN" != "localhost" ]; then
    cp deploy/nginx.conf /etc/nginx/sites-available/sim-world
    sed -i "s/YOUR_DOMAIN/$DOMAIN/g" /etc/nginx/sites-available/sim-world
    ln -sf /etc/nginx/sites-available/sim-world /etc/nginx/sites-enabled/sim-world
    rm -f /etc/nginx/sites-enabled/default
    nginx -t
    systemctl reload nginx
    certbot --nginx -d "$DOMAIN" --non-interactive --agree-tos -m "admin@$DOMAIN" || \
        echo "    WARNING: SSL cert failed. Configure manually with: certbot --nginx -d $DOMAIN"
else
    echo "    Skipping SSL (localhost). For production run with your domain as argument."
fi

echo "==> [9/9] Configure firewall"
ufw --force reset
ufw default deny incoming
ufw default allow outgoing
ufw allow 22/tcp    comment 'SSH'
ufw allow 80/tcp    comment 'HTTP'
ufw allow 443/tcp   comment 'HTTPS'
ufw --force enable
ufw status

echo ""
echo "============================================================"
echo "  sim-world deployed successfully!"
echo "  Dashboard: https://$DOMAIN"
echo "  API:       https://$DOMAIN/api/state"
echo "  Logs:      journalctl -u sim-world -f"
echo "============================================================"
