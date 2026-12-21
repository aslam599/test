fn meteor_horizon_screen_key(
    game: &crate::game::Game<'_>,
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
    key: &str,
    repeat: bool,
    canceled: &mut bool,
) {
    game.meteor_screen_key(screen.id, key, repeat, canceled);
}
