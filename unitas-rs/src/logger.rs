use std::{
    env,
    fs::File,
    io::{self, BufWriter, Write},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use colored::Colorize;

use crate::reverse_invoke;

pub struct Logger {
    output_file: Arc<Mutex<BufWriter<File>>>,
    start_time: Instant,
}

impl Logger {
    pub fn new() -> io::Result<Self> {
        reverse_invoke!();

        // as of now, the BepInEx directory is guaranteed to exist so create_buffered will not fail
        let output_file = env::current_exe().expect("failed to get current exe");
        let mut output_file = output_file.parent().unwrap();

        // logging should work regardless of expected directories existing
        let bepinex_dir = output_file.join("BepInEx");
        if bepinex_dir.is_dir() {
            output_file = &bepinex_dir;
        }

        let output_file = output_file.join("unitas-rs.log");
        let output_file = Arc::new(Mutex::new(BufWriter::new(File::create(output_file)?)));
        let output_file_thread = Arc::clone(&output_file);

        thread::spawn(move || {
            reverse_invoke!();
            loop {
                thread::sleep(Duration::from_secs(2));
                output_file_thread.lock().unwrap().flush().unwrap();
            }
        });

        Ok(Logger {
            output_file,
            start_time: Instant::now(),
        })
    }
}

impl log::Log for Logger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        reverse_invoke!();

        let time = self.start_time.elapsed().as_secs_f64();

        let level = record.level();
        let level = match level {
            log::Level::Error => level.as_str().red(),
            log::Level::Warn => level.as_str().yellow(),
            log::Level::Info => level.as_str().green(),
            log::Level::Debug => level.as_str().blue(),
            log::Level::Trace => level.as_str().cyan(),
        };
        let format = format!(
            "{}{time:.6} {} {}{} {}",
            "[".truecolor(76, 76, 76),
            level,
            record.target(),
            "]".truecolor(76, 76, 76),
            record.args()
        );
        println!("{format}");

        let mut output_file = self.output_file.lock().unwrap();
        if let Err(err) = writeln!(&mut output_file, "{format}") {
            println!("failed to write disk log: {err:?}");
        }
    }

    fn flush(&self) {
        reverse_invoke!();
        self.output_file.lock().unwrap().flush().unwrap();
    }
}
