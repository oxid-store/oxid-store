use loco_rs::cli;
use migration::Migrator;
use oxidstore::app::App;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    // `restore` replaces the database, so it runs without booting the app and its workers.
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("restore") {
        if let Err(e) = oxidstore::services::backup::restore_cli(&args[2..]).await {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    cli::main::<App, Migrator>().await
}
