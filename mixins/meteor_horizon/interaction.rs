fn meteor_horizon_interaction(
    game: &mut crate::game::Game<'_>,
    button: i32,
    canceled: &mut bool,
) {
    game.meteor_interaction(button, canceled);
}
