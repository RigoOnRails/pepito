use azalea::prelude::*;

const ADDRESS: &str = "0.0.0.0:25566";

#[tokio::main]
async fn main() -> AppExit {
    let account = Account::offline("Pepito");

    #[derive(Default, Clone, Component)]
    struct State;

    ClientBuilder::new()
        .set_handler(|bot, event, state: State| async {})
        .start(account, ADDRESS)
        .await
}
