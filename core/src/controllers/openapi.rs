use loco_rs::prelude::*;

use crate::services::openapi;

pub(crate) async fn show() -> Result<Response> {
    format::json(openapi::document())
}
