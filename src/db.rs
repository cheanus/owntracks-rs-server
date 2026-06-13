use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

use crate::config::DatabaseConfig;

pub async fn create_pool(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
    let conn_string = format!(
        "postgres://{}:{}@{}:{}/{}",
        config.user, config.password, config.host, config.port, config.dbname
    );

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&conn_string)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    let sql = include_str!("../migrations/001_create_locations.sql");
    sqlx::raw_sql(sql).execute(pool).await?;

    let sql = include_str!("../migrations/002_create_transitions_and_waypoints.sql");
    sqlx::raw_sql(sql).execute(pool).await?;

    Ok(())
}
