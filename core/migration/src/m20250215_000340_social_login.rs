use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        // One row per provider. Everything starts off; the secret is stored encrypted.
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS social_logins (
                 provider varchar(30) PRIMARY KEY,
                 enabled boolean NOT NULL DEFAULT false,
                 client_id text,
                 client_secret_encrypted text,
                 updated_at timestamptz NOT NULL DEFAULT now()
             )",
        )
        .await?;
        // Which account at the provider belongs to which customer.
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS customer_identities (
                 id uuid PRIMARY KEY,
                 customer_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
                 provider varchar(30) NOT NULL,
                 subject varchar(255) NOT NULL,
                 email varchar(255) NOT NULL,
                 created_at timestamptz NOT NULL DEFAULT now(),
                 UNIQUE (provider, subject)
             )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX IF NOT EXISTS idx_customer_identities_customer ON customer_identities (customer_id)",
        )
        .await?;
        // Short-lived and single-use: the sign-in in progress (state, PKCE verifier, nonce) and the
        // code a theme trades for a session. Only hashes of the secrets are kept.
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS social_login_states (
                 state_hash varchar(64) PRIMARY KEY,
                 provider varchar(30) NOT NULL,
                 code_verifier text NOT NULL,
                 nonce text NOT NULL,
                 return_to text NOT NULL,
                 expires_at timestamptz NOT NULL,
                 created_at timestamptz NOT NULL DEFAULT now()
             )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS social_login_codes (
                 code_hash varchar(64) PRIMARY KEY,
                 customer_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
                 expires_at timestamptz NOT NULL,
                 created_at timestamptz NOT NULL DEFAULT now()
             )",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared("DROP TABLE IF EXISTS social_login_codes").await?;
        db.execute_unprepared("DROP TABLE IF EXISTS social_login_states").await?;
        db.execute_unprepared("DROP TABLE IF EXISTS customer_identities").await?;
        db.execute_unprepared("DROP TABLE IF EXISTS social_logins").await?;
        Ok(())
    }
}
