use loco_rs::prelude::*;

use crate::services::checkout;

pub struct ReleaseExpiredOrders;

#[async_trait]
impl Task for ReleaseExpiredOrders {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "release_expired_orders".to_string(),
            detail: "Libera reservas de estoque de pedidos pending_payment expirados".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        let released = checkout::release_expired_reservations(ctx).await?;
        println!("Pedidos expirados liberados: {released}");
        Ok(())
    }
}
