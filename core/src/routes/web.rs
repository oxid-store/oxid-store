//! Pages and files served to browsers: media, the Admin panel and the storefront.
//! The health checks (`/_ping`, `/_health`, `/_readiness`) come from Loco's default routes.

use loco_rs::{controller::AppRoutes, prelude::*};

pub fn register(routes: AppRoutes) -> AppRoutes {
    routes
        .add_route(media())
        .add_route(admin_panel())
        .add_route(discovery())
        // Catch-all of the storefront theme
        .add_route(storefront())
}

fn media() -> Routes {
    use crate::controllers::storefront::media as handlers;

    Routes::new()
        .prefix("/media")
        .add("/{*path}", get(handlers::serve_media))
}

fn admin_panel() -> Routes {
    use crate::controllers::admin::spa as handlers;

    Routes::new()
        .add("/admin", get(handlers::admin_index))
        .add("/admin/{*path}", get(handlers::admin_wildcard))
}

/// Files read by search engines, AI answer engines and product catalogs
fn discovery() -> Routes {
    use crate::controllers::storefront::spa as handlers;

    Routes::new()
        .add("/robots.txt", get(handlers::robots))
        .add("/sitemap.xml", get(handlers::sitemap))
        .add("/llms.txt", get(handlers::llms))
        .add("/feeds/products.xml", get(handlers::product_feed))
}

fn storefront() -> Routes {
    use crate::controllers::storefront::spa as handlers;

    Routes::new()
        .add("/", get(handlers::store_index))
        .add("/{*path}", get(handlers::store_wildcard))
}
