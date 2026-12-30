//! What some rows of the settings menu do while nobody has chosen, one line each. The code behind the switch, the F1
//! menu and the launcher's list all take it from here: change the line and all three follow. (The table in
//! `docs/environment-variables.md` names the defaults too.)

/// "Even frames" (`XIAOHU_FG_EVEN_SHOW`). While nobody has chosen, true holds for DLSS frame generation alone: FSR and
/// MVFG have it once it is chosen (`xiaohu_gpu::dlssfg`).
pub const FG_EVEN_SHOW: bool = true;
/// "Steadier shadows on moving things" (`XIAOHU_GI_FRESH`).
pub const GI_FRESH: bool = false;
/// "Calmer indoor light" (`XIAOHU_GI_HOLD`): 0 off, 1 metal only, 2 everything.
pub const GI_HOLD: u8 = 0;
/// "Faster on Radeon" (`XIAOHU_RADEON_FAST`, `apps/xiaohu` `amd_try.rs`), for each series of cards by itself: true
/// is on where nobody has chosen, until the card was lost or a start ended with it (`radeon_fast_ended` in
/// `xiaohu_gpu::dred_after_hang`). Every other Radeon is off. (It is part of the shaders' key: whoever
/// changes a line here has all players of that series make their shaders anew. So only together with a
/// change to the translator, which does so anyway.)
pub const RADEON_FAST_RX_6000: bool = true;
pub const RADEON_FAST_RX_7000: bool = true;
pub const RADEON_FAST_RX_9000: bool = true;
/// FSR 3.1 where AMD's library also offers FSR 4 (`XIAOHU_FSR_VERSION` not set), for each series: true is 3.1.
/// (With "Faster on Radeon" it is 3.1 on both, whatever stands here.)
pub const FSR_3_ON_RX_6000: bool = false;
pub const FSR_3_ON_RX_7000: bool = false;
/// "Ray-traced reflections" (`XIAOHU_REFL_RAYS_HIGH`): 0 normal, 1 better, 2 best.
pub const REFL_RAYS_HIGH: u8 = 0;
/// "Window mode" on Automatic fills the screen on a monitor of the picture's own size too, so on every 16:9 one up to
/// 4K (`XIAOHU_FLIP_COVER_EQUAL`). True also gives the menu's and the launcher's row their fuller words.
pub const WINDOW_FILLS_SCREEN: bool = false;
/// "Room light" (`XIAOHU_AMBIENT_ROOM_NEAR`).
pub const AMBIENT_ROOM_NEAR: bool = false;
/// "2x or 3x by load" (`XIAOHU_FG_AUTO`): true is by the monitor's rate.
pub const FG_BY_LOAD: bool = false;
/// "Keep room for frame generation" (`XIAOHU_FG_ROOM`).
pub const FG_ROOM: bool = false;
/// "Steady frame rate" (`XIAOHU_LOAD_GOVERNOR`).
pub const LOAD_GOVERNOR: bool = false;
/// "Less detail while driving fast" (`XIAOHU_FAST_DETAIL`).
pub const FAST_DETAIL: bool = false;
/// "Sharper textures" (`XIAOHU_TEXTURES_FOR_SCREEN`, `xiaohu_gpu::finer_textures`).
pub const SCREEN_TEXTURES: bool = false;
/// "Sharper sun and lamp shadows" (`XIAOHU_SHARP_SHADOWS`, `apps/xiaohu` `sharp_shadows.rs`).
pub const SHARP_SHADOWS: bool = false;
/// "Load ahead while driving" (`XIAOHU_ROAD_AHEAD`).
pub const ROAD_AHEAD: bool = false;
/// "Console pace for hidden work" (`XIAOHU_CONSOLE_PACE`, `crate::console_pace`).
pub const CONSOLE_PACE: bool = false;
/// "Stand where I saved (experimental)" (`XIAOHU_SAVED_PLACE`, `apps/xiaohu` `saved_place.rs`).
pub const SAVED_PLACE: bool = false;
/// "Quicker controls" (`XIAOHU_BRAIN`, `xiaohu_gpu::brain`). True is for every card but Intel's, where nobody has
/// tried it: what counts is `xiaohu_gpu::brain::on_by_itself`, which the menu asks too.
pub const ADAPTIVE_FRAME: bool = true;
/// "Neural forecast" (`XIAOHU_BRAIN_NEURAL`, `xiaohu_gpu::brain`), by the same rule.
pub const NEURAL_FORECAST: bool = true;
/// "Skip what you can't see (experimental)" (`XIAOHU_SKIP_HIDDEN`, `xiaohu_gpu::brain`).
pub const SKIP_HIDDEN: bool = false;
/// "Tune for this PC (experimental)" (`XIAOHU_TUNE`, `xiaohu_gpu::tuner`).
pub const TUNE_PC: bool = false;
/// "Camera suite (experimental)" (`XIAOHU_CAMERA_SUITE`, `victory::camera_suite`).
pub const CAMERA_SUITE: bool = false;
/// "Phone photos as files" (`XIAOHU_PHONE_PHOTOS`, `xiaohu_hle::phone_photos`).
pub const PHONE_PHOTOS: bool = false;
/// "Fresh autosave before missions (experimental)" (`XIAOHU_FRESH_AUTOSAVE`, `xiaohu_hle::fresh_autosave`).
pub const FRESH_AUTOSAVE: bool = false;
