use azalea::{NoState, prelude::*};
use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Server address (host:port)
    #[arg(short, long, env = "PEPITO_SERVER", default_value = "localhost:25565")]
    server: String,
}

#[tokio::main]
async fn main() -> AppExit {
    let args = Args::parse();
    let account = Account::offline("Pepito");

    ClientBuilder::new()
        .set_handler(|bot, event, _state: NoState| async {})
        .start(account, args.server)
        .await
}
