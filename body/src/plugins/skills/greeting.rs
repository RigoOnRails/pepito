use azalea::{
    app::{Plugin, Update},
    client_chat::{ChatReceivedEvent, SendChatEvent, handle_send_chat_event},
    ecs::{
        message::{MessageReader, MessageWriter},
        schedule::IntoScheduleConfigs as _,
        system::Commands,
    },
};

use crate::{
    USERNAME,
    plugins::skills::gestures::{SpamCrouching, SpamJumping},
};

const GREETING_SPAM_CROUCHES: u8 = 2;
const GREETING_SPAM_JUMPS: u8 = 2;

pub struct GreetingPlugin;

impl GreetingPlugin {
    fn greet(
        mut chats: MessageReader<ChatReceivedEvent>,
        mut replies: MessageWriter<SendChatEvent>,
        mut commands: Commands,
    ) {
        for chat in chats.read() {
            let (Some(sender), content) = chat.packet.split_sender_and_content() else {
                continue;
            };

            if sender == USERNAME || content != "hi" {
                continue;
            }

            replies.write(SendChatEvent {
                entity: chat.entity,
                content: "hi! :)".to_string(),
            });

            // Coin flip on whether to jump or crouch.
            let mut pepito = commands.entity(chat.entity);
            if rand::random() {
                pepito.insert(SpamCrouching::new(GREETING_SPAM_CROUCHES));
            } else {
                pepito.insert(SpamJumping::new(GREETING_SPAM_JUMPS));
            }
        }
    }
}

impl Plugin for GreetingPlugin {
    fn build(&self, app: &mut azalea::app::App) {
        app.add_systems(Update, Self::greet.before(handle_send_chat_event));
    }
}
