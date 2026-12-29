use azalea::app::{PluginGroup, PluginGroupBuilder};

mod gestures;
mod greeting;

pub struct Plugins;

impl PluginGroup for Plugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(gestures::GesturesPlugin)
            .add(greeting::GreetingPlugin)
    }
}
