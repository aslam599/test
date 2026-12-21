fn meteor_horizon_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == crate::game::meteor_horizon_rt::ID {
        buttons.extend(game.meteor_settings());
    }
}
