////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Logging Support
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{
    sync::{Arc, Mutex, mpsc::Receiver},
    time::SystemTime,
};

pub struct LLogger {
    messages: Arc<Mutex<Vec<LogEntry>>>,
    rx: Receiver<LogEntry>,
}

impl LLogger {
    pub fn from(messages: Arc<Mutex<Vec<LogEntry>>>, rx: Receiver<LogEntry>) -> LLogger {
        LLogger { messages, rx }
    }
}

pub fn start_logger(logger: &LLogger) {
    for msg in &logger.rx {
        // println!("{msg:?}");
        let mut m = logger.messages.lock().unwrap();
        m.push(msg);
    }
}

#[derive(Debug, PartialEq, Clone, Eq, Ord, PartialOrd)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

#[derive(Debug, PartialEq, Clone)]
pub struct LogEntry {
    pub level: LogLevel,
    pub time: SystemTime,
    pub msg: String,
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;

    use super::*;

    #[test]
    fn find_single_betas_test() -> Result<()> {
        assert!(LogLevel::Error < LogLevel::Warn);
        assert!(LogLevel::Error < LogLevel::Info);
        assert!(LogLevel::Error < LogLevel::Debug);
        assert!(LogLevel::Warn < LogLevel::Info);
        assert!(LogLevel::Info < LogLevel::Debug);
        assert!(LogLevel::Info < LogLevel::Debug);
        Ok(())
    }
}
