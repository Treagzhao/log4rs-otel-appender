use log4rs::append::Append;
use log::Record;

#[derive(Debug)]
pub struct OtelAppender {
    // 可以添加配置字段，如 endpoint、service name 等
    service_name: String,
}

impl OtelAppender {
    pub fn new() -> Self {
        Self {
            service_name: "log4rs-otel-appender".to_string(),
        }
    }
}

impl Append for OtelAppender {
    fn append(&self, record: &Record<'_>) -> Result<(), anyhow::Error> {
        // 构建日志消息
        let message = format!("{}: {}", record.level(), record.args());
        
        // 打印日志，模拟发送到 OpenTelemetry
        // 实际使用时，这里应该调用 OpenTelemetry SDK 的 API
        println!("[OTEL] {} - {} - {} - {}:{}", 
                 self.service_name, 
                 record.level(), 
                 message, 
                 record.file().unwrap_or("unknown"), 
                 record.line().unwrap_or(0));
        
        // 注意：实际集成 OpenTelemetry 需要根据具体版本的 API 进行调整
        // 这里提供的是一个框架，需要根据实际使用的 OpenTelemetry 版本进行修改
        
        Ok(())
    }
    
    fn flush(&self) {
        // 刷新日志，确保所有日志都被发送
    }
}
