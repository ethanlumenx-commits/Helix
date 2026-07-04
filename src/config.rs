/// 配置模块
/// 
/// 职责：
/// - 定义配置结构体（从 .env 文件反序列化）
/// - 提供配置加载函数
/// 
/// 注意：负责配置的解析，不包含运行时状态

use serde::Deserialize;
use config::{Config, Environment};
use dotenv;


#[derive(Deserialize, Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RedisConfig {
    pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
}

// 加载配置
pub fn load_config() -> AppConfig {
    dotenv::dotenv().ok();

    let config = Config::builder()
        .add_source(Environment::default().separator("__"))
        .build()
        .unwrap();
        
    config.try_deserialize::<AppConfig>()
        .expect("failed to convert config to setting")
}