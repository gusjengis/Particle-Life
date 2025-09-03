use plinth_core::plinth_app::PlinthApp;
use plinth_util_temp::logging::log;

pub struct MyApp {
    particle_count: u64,
}
impl MyApp {
    pub(crate) fn new() -> Self {
        Self {
            particle_count: 600,
        }
    }
}

impl PlinthApp for MyApp {
    fn init(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            log("Hello from Rust!");
        }
    }
}
