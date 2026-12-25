mod bot;
mod graph;

use std::env;
use std::process::ExitCode;

use graph::Graph;

const SERVER: &str = "https://graph.facebook.com/v27.0";

fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Lỗi: {message}");
            ExitCode::FAILURE
        }
    }
}

fn start() -> Result<(), String> {
    let dry_run = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [option] if option == "--dry-run" => true,
        _ => return Err("cách dùng: bot-fanpage [--dry-run]".into()),
    };
    let page = setting("FB_PAGE_ID")?;
    if !page.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("FB_PAGE_ID phải là dãy số".into());
    }
    let graph = Graph::new(SERVER, &setting("FB_PAGE_TOKEN")?);
    bot::run(&graph, &page, dry_run)
}

fn setting(name: &str) -> Result<String, String> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("chưa đặt {name}, xem README.md"))
}
