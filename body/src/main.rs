mod plugins;

use azalea::prelude::*;
use clap::Parser;

const USERNAME: &str = "Pepito";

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
    let account = Account::offline(USERNAME);

    ClientBuilder::new()
        .add_plugins(plugins::Plugins)
        .start(account, args.server)
        .await
}
