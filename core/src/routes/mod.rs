//! All HTTP routes of the core: `api.rs` for `/api`, `web.rs` for everything a browser opens.

use loco_rs::controller::AppRoutes;

mod api;
mod web;

pub fn all() -> AppRoutes {
    web::register(api::register(AppRoutes::with_default_routes()))
}
