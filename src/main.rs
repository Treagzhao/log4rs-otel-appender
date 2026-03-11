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
    
    // 等待一段时间，确保日志被发送
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
}
