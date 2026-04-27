use std::panic;

use mpris::PlayerFinder;

fn main() {
    panic::set_hook(Box::new(|_| {
        println!("No music playing");
    }));

    let finder = PlayerFinder::new().unwrap();

    let player = finder.find_by_name("Spotify").unwrap();
    let metadata = player.get_metadata().unwrap();

    let artists = metadata
        .artists()
        .unwrap_or(vec!["Unknown Artist"])
        .join(", ");

    let title = metadata.title().unwrap_or("Unknown Title");

    let elapsed = player.get_position().map(|p| p.as_secs()).unwrap_or(0);
    let length = metadata.length().map(|l| l.as_secs()).unwrap_or(0);

    println!(
        "{} - {} [{}/{}]",
        artists,
        title,
        format_time(elapsed),
        format_time(length)
    );
}

fn format_time(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
