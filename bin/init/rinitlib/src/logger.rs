use std::io::Write;

#[derive(Debug)]
pub struct KernelLogger {
    pub file: std::fs::File,
    pub name: &'static str,
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum KernelLogLevel {
    KernEmerg = 0,
    KernAlert = 1,
    KernCrit = 2,
    KernErr = 3,
    KernWarning = 4,
    KernNotice = 5,
    KernInfo = 6,
    KernDebug = 7,
}

impl std::fmt::Display for KernelLogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Write::write_char(
            f,
            char::from_digit(*self as u32, 10).unwrap(),
        )
    }
}

impl KernelLogger {
    pub fn new(name: &'static str) -> Result<Self, std::io::Error> {
        std::fs::OpenOptions::new()
            .write(true)
            .open("/sdev/kmsg")
            .map(|file| Self { file, name })
    }

    pub fn info(&mut self, message: &str) {
        self.println(KernelLogLevel::KernInfo, message)
    }

    pub fn error(&mut self, message: &str) {
        self.println(KernelLogLevel::KernErr, message)
    }

    fn println(&mut self, level: KernelLogLevel, message: &str) {
        const MAX_PAYLOAD: usize = 900;
        for line in message.lines() {
            let mut rest = line;
            loop {
                let mut cut = rest.len().min(MAX_PAYLOAD);
                while !rest.is_char_boundary(cut) {
                    cut -= 1;
                }
                let (chunk, tail) = rest.split_at(cut);
                let _ = self.file.write_all(
                    format!("<{}>[{}] {}\n", level, self.name, chunk)
                        .as_bytes(),
                );
                if tail.is_empty() {
                    break;
                }
                rest = tail;
            }
        }
    }
}
