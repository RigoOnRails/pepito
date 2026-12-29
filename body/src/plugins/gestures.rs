use azalea::{
    ClientMovementState,
    app::Plugin,
    attack::handle_attack_queued,
    bot::JumpEvent,
    ecs::{
        entity::Entity,
        message::MessageWriter,
        schedule::IntoScheduleConfigs as _,
        system::{Commands, Query},
    },
    entity::{EntityGeometryUpdateSystems, Physics},
    movement::send_position,
    pathfinder::PathfinderSystems,
    physics::PhysicsSystems,
    prelude::*,
};

pub struct GesturesPlugin;

#[derive(Component)]
pub struct SpamJumping {
    remaining: u8,
}

impl SpamJumping {
    pub fn new(count: u8) -> Self {
        Self { remaining: count }
    }
}

#[derive(Component)]
pub struct SpamCrouching {
    remaining: u8,
    ticks: u8,
}

impl SpamCrouching {
    pub fn new(count: u8) -> Self {
        Self {
            remaining: count,
            ticks: 0,
        }
    }
}

impl GesturesPlugin {
    fn spam_jump(
        bots: Query<(Entity, &Physics, &mut SpamJumping)>,
        mut commands: Commands,
        mut jumps: MessageWriter<JumpEvent>,
    ) {
        for (entity, physics, mut spam_jumping) in bots {
            if !physics.on_ground() {
                continue;
            }

            jumps.write(JumpEvent { entity });
            spam_jumping.remaining -= 1;

            if spam_jumping.remaining == 0 {
                commands.entity(entity).remove::<SpamJumping>();
            }
        }
    }

    fn spam_crouch(
        bots: Query<(Entity, &mut ClientMovementState, &mut SpamCrouching)>,
        mut commands: Commands,
    ) {
        /// How long an entire crouch loop takes (400ms).
        const LOOP_TICKS: u8 = 8;

        for (entity, mut movement, mut spam_crouching) in bots {
            // Only crouch for the first half of the entire loop.
            movement.trying_to_crouch = spam_crouching.ticks < (LOOP_TICKS / 2);
            spam_crouching.ticks += 1;

            // Do nothing until the loop is finished.
            if spam_crouching.ticks != LOOP_TICKS {
                continue;
            }

            // Completed the loop. Count it & reset the timer.
            spam_crouching.remaining -= 1;
            spam_crouching.ticks = 0;

            if spam_crouching.remaining == 0 {
                commands.entity(entity).remove::<SpamCrouching>();
            }
        }
    }
}

impl Plugin for GesturesPlugin {
    fn build(&self, app: &mut azalea::app::App) {
        app.add_systems(
            GameTick,
            Self::spam_jump
                .after(PhysicsSystems)
                .ambiguous_with(EntityGeometryUpdateSystems)
                .ambiguous_with(PathfinderSystems)
                .ambiguous_with(handle_attack_queued)
                .ambiguous_with(send_position),
        );

        app.add_systems(GameTick, Self::spam_crouch.before(PhysicsSystems));
    }
}
