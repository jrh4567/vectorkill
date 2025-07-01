// Manager for attacks and cooldowns for entities.
// Not entirely sure how I want this to work yet, tbh.

// Needs some way to define what it looks like, maybe a .draw() and an enum to determine what it draws?
#[derive(Copy, Clone)]
pub(crate) struct Action {
    damage: i32,
    cooldown: f32
}

pub(crate) fn create_action() -> Action {
    Action {
        damage: 0,
        cooldown: 999.9,
    }
}
