# Production Deploy Guide (Store Owners & DevOps)

This guide covers **Journey 1 (Store Owner)** and production deployment for **Journey 2 (Custom Storefront)**. You do **not** need Rust, Node.js, or git installed on your server — only **Docker** and **Docker Compose**.

---

## 1. Quick Production Deploy (3 Minutes on Any VPS)

On your server (Hetzner, DigitalOcean, Linode, AWS EC2, or Home Lab), create a folder for your store:

```bash
mkdir -p ~/oxidstore && cd ~/oxidstore
```

Download the official `docker-compose.yml` and `.env.example`:

```bash
curl -O https://raw.githubusercontent.com/oxid-store/oxid-store/main/docker-compose.yml
curl -o .env https://raw.githubusercontent.com/oxid-store/oxid-store/main/.env.example
```

Edit `.env` and set strong production secrets:

```bash
# Required secrets
LOCO_ENV=production
APP_PORT=5150
POSTGRES_USER=oxidstore
POSTGRES_PASSWORD=$(openssl rand -hex 24)
POSTGRES_DB=oxidstore
JWT_SECRET=$(openssl rand -base64 32)
ENCRYPTION_KEY=$(openssl rand -hex 16)

# Optional: check for updates in /admin/settings
GITHUB_REPO=oxid-store/oxid-store
```

Start the stack (pulls the pre-built image from `ghcr.io/oxid-store/oxid-store:latest` — zero compilation):

```bash
docker compose up -d
```

Create your Store Owner admin account:

```bash
docker exec oxidstore_core oxidstore-cli task create_admin \
  email:owner@yourstore.com \
  password:"<choose-a-strong-password>"
```

Verify health:

```bash
curl http://localhost:5150/_ping
```

---

## 2. Putting It Behind HTTPS (Caddy, Traefik, or Coolify)

Never expose port `5150` directly to the public internet without TLS.

### Option A — Caddy (Automatic Let's Encrypt HTTPS)

```caddyfile
shop.yourdomain.com {
    reverse_proxy localhost:5150
}
```

### Option B — Coolify / Portainer

1. Create a new **Docker Compose** resource in Coolify or Portainer.
2. Paste `docker-compose.yml`, set `JWT_SECRET`, `ENCRYPTION_KEY`, and `POSTGRES_PASSWORD` in the environment variables panel.
3. Attach your domain (`shop.yourdomain.com`) to service `core` on port `5150` — HTTPS is provisioned automatically.

---

## 3. Deploying a Custom Storefront (Headless Setup)

If you built a custom frontend (Next.js, Nuxt, Vue, Astro) following the [Storefront Guide](./STOREFRONT_GUIDE.md):

1. Deploy **OxidStore Core** on your VPS at `https://api.yourdomain.com` (this also serves `/admin` for your team).
2. Deploy your custom Storefront on **Vercel**, **Cloudflare Pages**, **Netlify**, or your own container at `https://yourdomain.com`.
3. Configure your frontend's API base URL (e.g. `NEXT_PUBLIC_API_URL=https://api.yourdomain.com`).
4. On boot, your storefront fetches `GET /api/v1/storefront/settings` to automatically inherit store name, currency, locale, and units.

---

## 4. Media Storage in Production (S3 / Cloudflare R2 / MinIO)

By default, uploaded images are stored in `storage/media/` (`local-storage`). For production scale and CDN delivery:

1. Compile or download `s3-storage.oxid` (see [WebAssembly Plugins Guide](./PLUGINS_GUIDE.md)).
2. Upload it in **Admin → Plugins** (`/admin/plugins`).
3. Configure your Cloudflare R2, AWS S3, or self-hosted MinIO/RustFS bucket credentials (encrypted in PostgreSQL with **AES-256-GCM**).
4. Toggle it active — every new upload goes directly to your bucket.

---

## 5. The Storage Folder

Every file the store keeps lives in one folder, mounted at `/data/storage`:

| Folder | Content |
| :--- | :--- |
| `media/` | Uploads kept locally, served at `/media/...` |
| `plugins/` | Installed `.oxid` plugins and their previous versions |
| `themes/` | Uploaded storefront theme and its previous versions |
| `logs/` | Application logs, one JSON file per day (also printed to the console) |

Only `media/` is reachable over HTTP. Logs can contain personal data: restrict who reads them.
`LOG_MAX_FILES` (default 14) sets how many daily files are kept, and `LOG_TO_FILE=false` turns the
files off.

By default the folder is the `oxidstore_storage` Docker volume.

### Upgrading from the three-volume layout

Download the current `docker-compose.yml`, then run `docker compose pull && docker compose up -d`.
On first start the core copies media, plugins and themes into the new folders. The old files and
volumes are not deleted. Remove them only after checking the store and taking a backup.

If you keep an older compose file that sets `PLUGINS_PATH` or `STOREFRONT_PATH`, those folders are
still used.

### Using a folder on the host

```bash
mkdir -p storage
docker compose down
# Existing install only: bring the current files
docker run --rm -v oxidstore_storage:/from:ro -v "$PWD/storage":/to alpine cp -a /from/. /to/
# The core runs as user 10001
sudo chown -R 10001:10001 storage
echo 'STORAGE_DIR=./storage' >> .env
docker compose up -d
```

Create the folder before starting: if Docker creates it, it belongs to `root` and the core cannot
write to it.

---

## 6. Updating & Backups

### Manual Update (Recommended Default)

```bash
docker compose pull
docker compose up -d
```

Migrations run automatically on boot (`auto_migrate`).

### Optional 1-Click Updates from `/admin/settings`

If you want to trigger updates directly from the Admin panel, start with the `auto-update` profile (Watchtower sidecar):

```bash
# In .env:
UPDATE_WEBHOOK_URL=http://updater:8080/v1/update
UPDATE_WEBHOOK_TOKEN=your_random_updater_secret

# Start with updater sidecar:
docker compose --profile auto-update up -d
```

### Database Backup

```bash
docker exec oxidstore_postgres pg_dump -U oxidstore oxidstore > backup_$(date +%F).sql
```

### Files Backup

```bash
docker run --rm -v oxidstore_storage:/data:ro -v "$PWD":/backup alpine \
  tar czf /backup/storage_$(date +%F).tar.gz -C /data .
```

With `STORAGE_DIR`, archive that folder instead. Keep a copy of `.env` too: without
`ENCRYPTION_KEY`, saved plugin credentials cannot be read.
