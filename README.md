# log4rs-appender

## 项目介绍

log4rs-appender 是一个为 log4rs 日志库实现的自定义 appender，用于将日志转发到 OpenTelemetry。

log4rs-appender is a custom appender for the log4rs logging library, designed to forward logs to OpenTelemetry.

## 功能特点

- **简单易用**：提供了简洁的 API，易于集成到现有项目中
- **灵活配置**：支持自定义服务名称等配置选项
- **完整的日志信息**：包含服务名称、日志级别、消息内容、文件路径和行号
- **同步实现**：可以在同步或异步环境中使用
- **可扩展**：预留了配置字段，方便后续扩展

- **Easy to use**: Provides a simple API for easy integration into existing projects
- **Flexible configuration**: Supports custom service name and other configuration options
- **Complete log information**: Includes service name, log level, message content, file path, and line number
- **Synchronous implementation**: Can be used in both synchronous and asynchronous environments
- **Extensible**: Reserved configuration fields for future extensions

## 安装

在 `Cargo.toml` 文件中添加以下依赖：

Add the following dependencies to your `Cargo.toml` file:

```toml
[dependencies]
log4rs = "1.4.0"
opentelemetry = "0.31.0"
opentelemetry_sdk = "0.31.0"
opentelemetry-otlp = "0.31.0"
tokio = { version = "1.0", features = ["full"] }
log = "0.4.0"
anyhow = "1.0.0"
```

## 使用方法

### 1. 导入 OtelAppender

```rust
use log4rs::config::{Appender, Config, Root};

mod otel_appender;
use otel_appender::OtelAppender;
```

### 2. 配置 log4rs

```rust
// 初始化 log4rs
let otel_appender = Appender::builder()
    .build("otel", Box::new(OtelAppender::new()));

let config = Config::builder()
    .appender(otel_appender)
    .build(Root::builder()
        .appender("otel")
        .build(log::LevelFilter::Info))
    .expect("Failed to build log4rs config");

log4rs::init_config(config).expect("Failed to initialize log4rs");
```

### 3. 记录日志

```rust
// 测试日志
log::info!("Hello, OpenTelemetry!");
log::warn!("This is a warning");
log::error!("This is an error");
```

## 示例代码

### 同步环境

```rust
use log4rs::config::{Appender, Config, Root};

mod otel_appender;
use otel_appender::OtelAppender;

fn main() {
    // 初始化 log4rs
    let otel_appender = Appender::builder()
        .build("otel", Box::new(OtelAppender::new()));
    
    let config = Config::builder()
        .appender(otel_appender)
        .build(Root::builder()
            .appender("otel")
            .build(log::LevelFilter::Info))
        .expect("Failed to build log4rs config");
    
    log4rs::init_config(config).expect("Failed to initialize log4rs");
    
    // 测试日志
    log::info!("Hello, OpenTelemetry!");
    log::warn!("This is a warning");
    log::error!("This is an error");
}
```

### 异步环境

```rust
use log4rs::config::{Appender, Config, Root};

mod otel_appender;
use otel_appender::OtelAppender;

#[tokio::main]
async fn main() {
    // 初始化 log4rs
    let otel_appender = Appender::builder()
        .build("otel", Box::new(OtelAppender::new()));
    
    let config = Config::builder()
        .appender(otel_appender)
        .build(Root::builder()
            .appender("otel")
            .build(log::LevelFilter::Info))
        .expect("Failed to build log4rs config");
    
    log4rs::init_config(config).expect("Failed to initialize log4rs");
    
    // 测试日志
    log::info!("Hello, OpenTelemetry!");
    log::warn!("This is a warning");
    log::error!("This is an error");
    
    // 等待一段时间，确保日志被处理
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
}
```

## 输出示例

```
[OTEL] log4rs-otel-appender - INFO - INFO: Hello, OpenTelemetry! - src/main.rs:22
[OTEL] log4rs-otel-appender - WARN - WARN: This is a warning - src/main.rs:23
[OTEL] log4rs-otel-appender - ERROR - ERROR: This is an error - src/main.rs:24
```

## 后续扩展

1. **集成真实的 OpenTelemetry SDK**：根据实际使用的 OpenTelemetry 版本，调用相应的 API 发送日志
2. **添加配置选项**：支持通过配置文件或代码设置 OpenTelemetry 的相关参数
3. **异步处理**：考虑使用异步方式发送日志，提高性能
4. **错误处理**：添加更完善的错误处理机制

## 许可证

MIT

## License

MIT
