use crate::config;
use sqlx::postgres::{PgPool,PgPoolOptions};
use thiserror::Error;
use tracing::info;
use std::time::Duration;


#[derive(Error, Debug)]
pub enum ConnectionError {
    #[error("Failed to connect to Postgres")]
    ConnectionFailed(#[from] sqlx::Error),
}

pub async fn connect() -> Result<PgPool, ConnectionError> {
    let database_url = config::load_config().database.url;

    let pool = PgPoolOptions::new()
        .max_connections(16)//最大连接数
        .min_connections(2)//最小连接数
        .acquire_timeout(Duration::from_secs(10))//获取连接超时时间
        .idle_timeout(Duration::from_secs(300))//空闲连接超时时间
        .max_lifetime(Duration::from_secs(1800))//连接最大生命周期30分钟
        .test_before_acquire(true)//在获取连接之前进行测试
        .connect(&database_url)
        .await?;
    
    info!("Connected to Postgres");

    Ok(pool)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_connect() {
        let pool = connect().await.unwrap();
        let row: (i32,) = sqlx::query_as("SELECT 1")
            .fetch_one(&pool)
            .await.expect("Failed to execute query");
        assert_eq!(row.0, 1);
    }
}