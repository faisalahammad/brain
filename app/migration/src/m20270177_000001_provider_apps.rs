use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

// The apps a site admin registered at each network (Meta, Threads, LinkedIn, X, TikTok,
// Pinterest, Google), saved from the admin console instead of set as environment variables. A
// saved row replaces the environment's id and secret for that provider. `client_secret` and
// `extra` (Meta's and Threads' webhook verify token) are sealed with `ENCRYPTION_KEY` like the
// account tokens; `client_id` is public (it is in every authorize link). Additive only: the old
// brain ignores the table.
const UP: &str = r#"
CREATE TABLE provider_apps (
  provider text PRIMARY KEY
    CHECK (provider IN ('meta', 'threads', 'linkedin', 'x', 'tiktok', 'pinterest', 'google')),
  client_id text NOT NULL,
  client_secret bytea NOT NULL,
  extra bytea,
  updated_at timestamptz NOT NULL DEFAULT now(),
  updated_by uuid REFERENCES users (id) ON DELETE SET NULL);"#;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection().execute_unprepared(UP).await.map(|_| ())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let sql = "DROP TABLE IF EXISTS provider_apps;";
        m.get_connection().execute_unprepared(sql).await.map(|_| ())
    }
}
