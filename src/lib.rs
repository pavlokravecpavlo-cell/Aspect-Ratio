use std::sync::atomic::{AtomicUsize, Ordering};

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Hooks, Host, Registrar, RegistrationContext, SettingSpec,
};

// The order must match the options registered below. 0.0 = off.
const RATIOS: [f32; 7] = [0.0, 4.0 / 3.0, 5.0 / 4.0, 16.0 / 10.0, 16.0 / 9.0, 21.0 / 9.0, 1.0];
const NAMES: [&str; 7] = ["off", "4_3", "5_4", "16_10", "16_9", "21_9", "1_1"];

static SELECTED: AtomicUsize = AtomicUsize::new(0);

/// Horizontal view-space scale for a window of `width` x `height`.
pub fn x_scale(width: u32, height: u32) -> f32 {
    let target = RATIOS[SELECTED.load(Ordering::Relaxed)];
    if target == 0.0 || width == 0 || height == 0 {
        return 1.0;
    }
    (width as f32 / height as f32) / target
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let options = NAMES.map(|n| format!("aspect_ratio.ratio.{n}"));
        let spec = SettingSpec::choice("ratio", "aspect_ratio.setting.ratio", options, 1);
        if let Err(error) = registrar.register_setting(spec) {
            eprintln!("aspect_ratio: setting not registered: {error}");
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let index = host
            .setting("aspect_ratio", "ratio")
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|i| *i < RATIOS.len())
            .unwrap_or(1);
        SELECTED.store(index, Ordering::Relaxed);
    }
}
