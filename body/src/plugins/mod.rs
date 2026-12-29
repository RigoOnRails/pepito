mod skills;

use azalea::app::{PluginGroup, PluginGroupBuilder};

pub struct Plugins;

impl PluginGroup for Plugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add_group(skills::SkillPlugins)
    }
}
