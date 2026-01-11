use std::env;
use std::io::{self, Write};
use std::{thread, time};
fn main() {
    let args: Vec<String> = env::args().collect();

    let flexable = &args[1];
    //flex algorithm
    for c in flexable.chars() {
        for i in '0'..c {
            print!("{i}");

            //flush the print buffer
            io::stdout().flush().unwrap();

            //sleep
            thread::sleep(time::Duration::from_millis(2));

            print!("\u{8} \u{8}");
            io::stdout().flush().unwrap();
        }

        print!("{c}");
        io::stdout().flush().unwrap();
    }
}
