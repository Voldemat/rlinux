fn init(logger: &mut rinitlib::logger::KernelLogger) -> Result<(), String> {
    Ok(())
}

fn main() {
    let mut logger = match rinitlib::logger::KernelLogger::new("rinit") {
        Ok(l) => l,
        Err(e) => {
            return;
        }
    };
    if let Err(e) = init(&mut logger) {
        logger.error(&e);
    };
    rinitlib::loop_forever();
}
