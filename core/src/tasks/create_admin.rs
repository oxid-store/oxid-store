use loco_rs::prelude::*;

use crate::services::auth;

pub struct CreateAdmin;

#[async_trait]
impl Task for CreateAdmin {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "create_admin".to_string(),
            detail: "Cria um usuário administrador (args: email:... password:... name:...)"
                .to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let email = vars.cli_arg("email").map_err(|_| {
            Error::BadRequest("informe o argumento email:<email>".to_string())
        })?;
        let password = vars.cli_arg("password").map_err(|_| {
            Error::BadRequest("informe o argumento password:<senha>".to_string())
        })?;
        let name = vars.cli_arg("name").unwrap_or("Admin").to_string();

        let user = auth::create_user_with_role(
            ctx,
            name,
            email.to_string(),
            password.to_string(),
            "admin",
        )
        .await?;

        println!(
            "Admin criado com sucesso! id={} email={} role={}",
            user.id, user.email, user.role
        );
        Ok(())
    }
}
