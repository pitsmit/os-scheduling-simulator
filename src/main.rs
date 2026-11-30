pub mod color;
pub mod config;
pub mod kernel;
pub mod task;

use std::io::Write;

use crate::config::Config;
use crate::kernel::Kernel;

fn main() {
    let mut kernel = Kernel::new(Config::get_dt());

    loop {
        kernel.work();
        kernel.sync_time();
        print!("\r\x1B[K{}", kernel);
        std::io::stdout().flush().unwrap();
    }
}
