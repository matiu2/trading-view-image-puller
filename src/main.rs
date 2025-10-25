use std::io::{self, Read};

fn main() {
    let mut symbol = String::new();
    io::stdin()
        .read_to_string(&mut symbol)
        .expect("failed to read stdin");
    let symbol = symbol.trim();

    let mut clipboard = arboard::Clipboard::new().expect("failed to access clipboard");
    let clipboard_url = clipboard
        .get_text()
        .expect("clipboard did not contain text");
    let clipboard_url = clipboard_url.trim();

    let snapshot_id = extract_snapshot_id(clipboard_url)
        .expect("clipboard URL missing /x/<id>/ segment");
    let first_char = snapshot_id
        .chars()
        .next()
        .expect("snapshot id was unexpectedly empty")
        .to_ascii_lowercase();
    let image_url = format!(
        "https://s3.tradingview.com/snapshots/{}/{}.png",
        first_char, snapshot_id
    );

    println!(
        "[![{}]({})]({})",
        symbol,
        image_url,
        clipboard_url
    );
}

fn extract_snapshot_id(url: &str) -> Option<&str> {
    let start = url.split("/x/").nth(1)?;
    let id = start.trim_matches('/');
    if id.is_empty() { None } else { Some(id) }
}
