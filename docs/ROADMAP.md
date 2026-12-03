# Roadmap

This page lists planned work. Nothing here is available until it appears in the other guides.

## Product rule

The core holds the data, the business rules and the events that every store needs. Anything that
talks to a specific outside service (carrier, ERP, payment gateway, e-mail vendor) is a plugin.

## 1. Project foundations

- CI running backend tests and the Admin and storefront builds on every pull request.
- Production deploy guide: generate secrets with a shell command instead of writing `$(openssl ...)`
  inside `.env`, and start from production values.
- Documentation fixes: the `CHANGE_ME_BASE64` step and the MCP tool count and scopes in the README,
  `PLUGIN_ENCRYPTION_KEY` in the architecture guide, and backup and restore of media, plugins,
  theme and `ENCRYPTION_KEY`.
- Restricted CORS in production and rate limiting, starting with authentication.
- Contributor license agreement, changelog and a policy for reporting vulnerabilities.

## 2. SEO and GEO (search engines and AI answer engines)

Storefront themes stay static (Vue or any other stack) and are still uploaded as a `.zip`. The core
renders what crawlers need into the theme's `index.html`:

- Title, description and Open Graph tags per page.
- Structured data for products (price, availability, manufacturer) and the organization.
- The page text as HTML, matching what shoppers see.
- `sitemap.xml`, `robots.txt`, `llms.txt` and a machine-readable product feed.
- A store setting to allow or block AI crawlers.

Externally hosted frontends (for example Next.js or Nuxt) handle their own SEO through the public API.

## 3. Privacy (LGPD and GDPR)

- Cookie notice in the default storefront with accept, reject and preferences. Analytics scripts
  load only after consent, and consent is recorded.
- Privacy policy and terms pages editable in the Admin.
- Customers can download their data and delete their account. Orders are anonymized, not deleted,
  because of tax record obligations.

## 4. After-sales and integrations

| Core | Plugin |
| :--- | :--- |
| Shipment on the order: carrier, tracking code, link and status, editable by hand | Labels and tracking updates (carrier) |
| Return request, reason, approval and restocking | Reverse logistics (carrier) |
| Refund record | Money refund (payment gateway) |

This needs a new `integration` plugin type that receives domain events, returns a limited set of
actions validated by the core, accepts inbound webhooks and runs scheduled tasks.

## 5. Later

- Password recovery and transactional e-mail (delivery by plugin).
- Admin user management, category tree, CSV import and export, taxes.
- OpenAPI reference and a store owner guide.
- An official server-rendered storefront template.
