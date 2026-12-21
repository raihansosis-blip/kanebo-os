use std::env;
use std::os::unix::process::CommandExt;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let err = Command::new("/usr/local/bin/kanebo-install").args(&args).exec();
    eprintln!("kanebo-boot-mode: cannot exec kanebo-install: {}", err);
    std::process::exit(1);
}
