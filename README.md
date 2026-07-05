# Helix - 量化交易平台

Helix 是一个基于 Rust 构建的高性能量化交易平台，专注于加密货币交易自动化和数据分析。

## 🚀 技术栈

- **语言**: Rust (Edition 2024)
- **异步运行时**: Tokio
- **Web 框架**: Axum
- **数据库**: PostgreSQL (通过 SQLx)
- **缓存**: Redis
- **HTTP 客户端**: Reqwest
- **日志系统**: Tracing
- **配置管理**: Config + Dotenv
- **序列化**: Serde

## 📁 项目结构

```
Helix/
├── src/
│   ├── config.rs      # 配置管理模块
│   ├── logger.rs      # 日志系统模块
│   ├── db/
│   │   ├── mod.rs     # 数据库模块入口
│   │   └── connection.rs  # 数据库连接管理
│   ├── lib.rs         # 库文件入口
│   └── main.rs        # 应用程序入口
├── Cargo.toml         # 项目依赖配置
├── .env               # 环境变量配置
└── .gitignore         # Git 忽略文件配置
```

## 🔧 核心功能

### 1. 数据库连接管理
- 使用 SQLx 实现类型安全的数据库操作
- 支持 PostgreSQL 数据库连接池
- 异步数据库操作支持

### 2. 日志系统
- 基于 Tracing 的结构化日志
- 支持日志级别过滤
- 日志文件输出和环境变量配置

### 3. 配置管理
- 支持 `.env` 环境变量文件
- 灵活的配置加载机制
- 多环境配置支持

### 4. 异步处理
- 完整的 Tokio 异步运行时支持
- 高性能并发处理能力
- WebSocket 支持（预留）

## 🛠️ 安装和运行

### 前置要求

- Rust 工具链 (建议使用 rustup 安装)
- PostgreSQL 数据库
- Redis 服务器（可选，用于缓存）

### 安装步骤

1. 克隆项目
```bash
git clone <repository-url>
cd Helix
```

2. 配置环境变量
复制 `.env.example` 为 `.env` 并填写相应的配置：
```bash
cp .env.example .env
```

3. 构建项目
```bash
cargo build
```

4. 运行项目
```bash
cargo run
```

## 📝 开发指南

### 添加新功能

1. 在 `src/` 目录下创建新的模块文件
2. 在 `src/lib.rs` 中导出新模块
3. 更新 `Cargo.toml` 添加必要的依赖

### 数据库迁移

使用 SQLx 的迁移功能：
```bash
sqlx migrate add <migration_name>
sqlx migrate run
```

## 🔒 安全注意事项

- 不要将 `.env` 文件提交到版本控制系统
- 定期更新依赖包以修复安全漏洞
- 使用强密码和安全的数据库连接字符串

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📄 许可证

本项目采用 MIT 许可证
