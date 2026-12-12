use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        // The browser that starts a Google sign-in leaves a random `binding` with the theme; only
        // its hash is kept here, with the state and then with the login code. A sign-in in
        // progress before this migration has no binding and can no longer be finished (it lives
        // a few minutes at most).
        db.execute_unprepared(
            "ALTER TABLE social_login_states ADD COLUMN IF NOT EXISTS binding_hash varchar(64)",
        )
        .await?;
        db.execute_unprepared(
            "ALTER TABLE social_login_codes ADD COLUMN IF NOT EXISTS binding_hash varchar(64)",
        )
        .await?;
        // Customers whose e-mail was proven by owning the mailbox (code sign-in, password reset,
        // Google sign-in). Password registration does not prove it, so a password account that is
        // not here loses its password when Google links to it. Customers who already have a
        // Google account linked are counted as proven.
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS customer_email_proofs (
                 customer_id uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
                 verified_at timestamptz NOT NULL DEFAULT now()
             )",
        )
        .await?;
        db.execute_unprepared(
            "INSERT INTO customer_email_proofs (customer_id)
             SELECT DISTINCT customer_id FROM customer_identities
             ON CONFLICT DO NOTHING",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared("DROP TABLE IF EXISTS customer_email_proofs").await?;
        db.execute_unprepared("ALTER TABLE social_login_codes DROP COLUMN IF EXISTS binding_hash").await?;
        db.execute_unprepared("ALTER TABLE social_login_states DROP COLUMN IF EXISTS binding_hash").await?;
        Ok(())
    }
}
