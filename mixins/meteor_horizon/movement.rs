fn meteor_horizon_movement(
    game: &crate::game::Game<'_>,
    forward: &mut f32,
    strafe: &mut f32,
    jump: &mut bool,
    sneak: &mut bool,
) {
    game.meteor_movement_input(forward, strafe, jump, sneak);
}
