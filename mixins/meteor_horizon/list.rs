fn meteor_horizon_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    use crate::game::meteor_horizon_rt as m;
    mods.push(crate::game::native_hooks::NativeMod {
        id: m::ID.into(),
        title: format!("{} {}", m::NAME, m::VERSION),
        description: m::DESCRIPTION.into(),
        keys: m::KEYS
            .iter()
            .map(|(name, label)| {
                [
                    (*name).to_string(),
                    (*label).to_string(),
                    "key.keyboard.unknown".to_string(),
                ]
            })
            .collect(),
    });
}
