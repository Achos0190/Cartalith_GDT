// Pass-through rustc wrapper: its own path enters the names of the workspace crates, so lanes sharing a target dir do not share them.
fn main() {
    let mut a = std::env::args_os().skip(1);
    let s = std::process::Command::new(a.next().expect("a command")).args(a).status().expect("the command starts");
    std::process::exit(s.code().unwrap_or(1));
}
