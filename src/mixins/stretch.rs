fn stretch(game: &Game<'_>, pose: glam::Mat4) -> glam::Mat4 {
    let x = game.renderer.as_ref().map_or(1.0, |r| {
        ::mod_aspect_ratio::x_scale(r.config.width, r.config.height)
    });
    glam::Mat4::from_scale(glam::Vec3::new(x, 1.0, 1.0)) * pose
}
