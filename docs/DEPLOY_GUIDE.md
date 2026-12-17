# Production Deploy Guide (Store Owners & DevOps)

This guide covers **Journey 1 (Store Owner)** and production deployment for **Journey 2 (Custom Storefront)**. You do **not** need Rust, Node.js, or git installed on your server — only **Docker** and **Docker Compose**.

---

## 1. Quick Production Deploy (3 Minutes on Any VPS)

On your server (Hetzner, DigitalOcean, Linode, AWS EC2, or Home Lab), create a folder for your store:

```bash
mkdir -p ~/oxidstore && cd ~/oxidstore
```

Download the official `docker-compose.yml`:

```bash
curl -O https://raw.githubusercontent.com/oxid-store/oxid-store/main/docker-compose.yml
```

Create `.env` with production values. Run this block in the shell: it generates the secrets and
writes them to the file. (`$(openssl ...)` typed inside a `.env` file is not executed.)

```bash
cat > .env <<EOF
LOCO_ENV=production
APP_PORT=5150
APP_HOST=https://shop.yourdomain.com
POSTGRES_USER=oxidstore
POSTGRES_PASSWORD=$(openssl rand -hex 24)
POSTGRES_DB=oxidstore
JWT_SECRET=$(openssl rand -base64 32)
ENCRYPTION_KEY=$(openssl rand -hex 32)
# Optional: check for updates in /admin/settings
GITHUB_REPO=oxid-store/oxid-store
EOF
chmod 600 .env
```

Keep a copy of `.env` in a safe place. Do not run the block again on an existing store: the new
values would not match the database password, and saved plugin credentials could not be read.

Start the stack (pulls the pre-built image from `ghcr.io/oxid-store/oxid-store:latest` — zero compilation):

```bash
docker compose up -d
```

Create your Store Owner admin account:

```bash
docker exec oxidstore_core /app/oxidstore task create_admin \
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

### Network Security

- **Origins (CORS):** by default only the store's own origin can call the API from a browser. For a
  frontend on another domain, set `CORS_ALLOW_ORIGINS=https://shop.example.com` (comma separated;
  `*` allows any origin).
- **Rate limits:** per address and per minute, 10 sign-ins, 5 registrations, 10 password changes and
  20 coupon attempts. An e-mail with 20 wrong passwords in 15 minutes is blocked for the rest of
  that period. Blocked calls get HTTP `429`. `RATE_LIMIT_ENABLED=false` turns the limits off.
- **Rate limits on buying:** per address. The numbers below are the defaults; change one with its
  variable. Customers who share an address (an office, some mobile networks) share the limit.

  | Route | Default | Variable |
  | :--- | :--- | :--- |
  | Create a cart | 60 in 10 minutes | `RATE_LIMIT_CART` |
  | Place an order | 15 in 15 minutes | `RATE_LIMIT_CHECKOUT` |
  | Pay an order, subscribe (shared) | 10 in 15 minutes | `RATE_LIMIT_PAYMENT` |
  | Shipping quote | 60 in 10 minutes | `RATE_LIMIT_SHIPPING` |
  | ZIP code lookup | 60 in 10 minutes | `RATE_LIMIT_ADDRESS` |
  | Message on an order | 20 in 10 minutes | `RATE_LIMIT_ORDER_MESSAGES` |
- **Reverse proxy:** the client address is read from `X-Forwarded-For` only when the connection
  comes from a private network address, as with Caddy, Traefik or Coolify on the same server.
  Do not publish port `5150` to the internet.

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

1. Download `s3-storage.oxid` from the [plugin's releases](https://github.com/oxid-store/oxid-store-plugin-s3-storage/releases) (or build it from that repository).
2. Upload it in **Admin → Plugins** (`/admin/plugins`).
3. Configure your Cloudflare R2, AWS S3, or self-hosted MinIO/RustFS bucket credentials (encrypted in PostgreSQL with **AES-256-GCM**).
4. Toggle it active — every new upload goes directly to your bucket.

---

## E-mail and Admin Sign-in

Set up delivery in **Admin → Security & e-mail** (`/admin/security`): SMTP host, port, encryption,
user, password and sender. The password is stored encrypted. An active `email` plugin replaces SMTP.
Send a test message before you rely on it. Set `APP_HOST` to the public address of the store: it
is used in the links sent by e-mail.

The store e-mails sign-in codes, password reset links and, unless turned off, order updates.

### Sign-in codes

On a device it does not remember, the Admin asks for a 6-digit code after the password. The code is
valid for 10 minutes and 5 attempts. A remembered device skips it for 30 days; revoke devices on
the same page. Changing a password through the reset link forgets every device.

| `ADMIN_LOGIN_CODE` | When the code is asked |
| :--- | :--- |
| `auto` (default) | In production, once e-mail delivery is configured. Always in development. |
| `on` | Always |
| `off` | Never |

Without e-mail delivery, a production store in `auto` signs in with the password only, and the
dashboard says so.

### When e-mail is down

Enter e-mail and password in the Admin, then issue a code on the server:

```bash
docker exec oxidstore_core /app/oxidstore task admin_login_code email:owner@yourstore.com
```

`ADMIN_LOGIN_CODE_IN_LOG=true` also writes codes and password reset links to the log. It is off by
default in production because it defeats the second step for anyone who can read the logs. Turn it
on only while you fix delivery. In development they are always written to the log.

---

## Search Engines and AI Crawlers

Set `APP_HOST` to the public address of the store: canonical links, the sitemap and the product feed
use it. Then submit `https://yourstore.com/sitemap.xml` to the search consoles, and
to sell on Google, turn on **Admin → Plugins → Google Merchant Center** (off by default) and add
`https://yourstore.com/feeds/products.xml` there.

**Admin → Settings → Allow AI crawlers** controls the AI rules in `robots.txt` and whether
`llms.txt` is published. `robots.txt` is a request: bots that ignore it need a block at your proxy
or CDN.

---

## Privacy

In **Admin → Privacy** write the privacy policy and the terms (the store ships none: have them
reviewed for your business), and register analytics or marketing scripts. They load only after the
visitor consents. Consent records keep a random browser identifier, the choice and the policy version,
without IP address.

The marketing opt-in is a separate choice on the customer account, off by default, stored with date
and origin (signup, checkout or account page). The customer page of the Admin shows it, the store
cannot change it, and it goes with the data export and the account deletion.

A customer deletes the account in the storefront, or you do it on the customer page of the Admin.
Names, e-mail, document, phone, addresses, carts and order messages are erased. Orders stay with their
amounts, items and region (postal code, city, state, country). This cannot be undone. Copies also live
in your backups, logs, e-mail provider, payment gateway and webhook receivers: handle them according to
your policy.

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

### Backups from the Admin

Open **System → Backups**, choose a password and click **Back up now**. One file holds the
database, images, files of digital products, plugins and the theme. Turn on the daily backup to
have one made every day; the store keeps the last 7 by default, in `storage/backups/`.

Keep three things **outside the server**:

- a downloaded copy of the backup, because the files on the server are lost with the server;
- the backup password, because without it the file does not open;
- the `ENCRYPTION_KEY` from your `.env`, which is not in the backup. Without it the saved keys of
  plugins and of e-mail have to be typed again after a restore.

### Restore

On a server with your `docker-compose.yml` and `.env`, with the store stopped:

```bash
docker compose up -d postgres
docker compose run --rm -v "$PWD/backup.tar.gz.age:/tmp/backup.tar.gz.age:ro" core \
  restore /tmp/backup.tar.gz.age
docker compose up -d
```

It asks for the backup password. It refuses to touch a database that already has a store in it;
add `--force` to replace that store with the backup. The backup can come from the same version or
an older one, not from a newer one.

### Opening a backup on your own machine

With Docker and a clone of this repository:

```bash
scripts/restore-local.sh ~/Downloads/oxidstore-....tar.gz.age
# http://localhost:5160/admin, with the same e-mail and password as the original
scripts/restore-local.sh --remove   # when you are done
```

The copy is restored with `--local`: plugins, webhooks, e-mail and social login start off, so it
does not e-mail or charge your customers. It still contains their personal data.

### Backing up by hand

```bash
docker exec oxidstore_postgres pg_dump -U oxidstore oxidstore > backup_$(date +%F).sql
docker run --rm -v oxidstore_storage:/data:ro -v "$PWD":/backup alpine \
  tar czf /backup/storage_$(date +%F).tar.gz -C /data .
```
