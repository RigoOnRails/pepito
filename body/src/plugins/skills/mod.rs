mod gestures;
mod greeting;

use azalea::app::{PluginGroup, PluginGroupBuilder};

pub struct SkillPlugins;

impl PluginGroup for SkillPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(gestures::GesturesPlugin)
            .add(greeting::GreetingPlugin)
    }
}
