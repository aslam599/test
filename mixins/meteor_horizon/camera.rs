fn meteor_horizon_camera(
    game: &crate::game::Game<'_>,
    position: &mut [f64; 3],
    yaw: &mut f32,
    pitch: &mut f32,
) {
    game.meteor_camera_pose(position, yaw, pitch);
}
