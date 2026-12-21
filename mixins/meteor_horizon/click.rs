fn meteor_horizon_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    if mod_id == crate::game::meteor_horizon_rt::ID {
        game.meteor_settings_click(button);
    }
}
