use azalea::{NoState, prelude::*};

const ADDRESS: &str = "0.0.0.0:25566";

#[tokio::main]
async fn main() -> AppExit {
    let account = Account::offline("Pepito");

    ClientBuilder::new()
        .set_handler(|bot, event, _state: NoState| async {})
        .start(account, ADDRESS)
        .await
}
