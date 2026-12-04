use loco_rs::prelude::*;

use crate::services::admin_login;

pub struct AdminLoginCode;

#[async_trait]
impl Task for AdminLoginCode {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "admin_login_code".to_string(),
            detail: "Gera um código de acesso ao Admin quando o e-mail falha (args: email:...)"
                .to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let email = vars
            .cli_arg("email")
            .map_err(|_| Error::BadRequest("informe o argumento email:<email>".to_string()))?;
        let code = admin_login::issue_recovery_code(ctx, email).await?;
        println!("Código de acesso (válido por 10 minutos): {code}");
        Ok(())
    }
}
