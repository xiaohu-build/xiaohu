//! Stable ABI event payloads shared by the presenter, input and audio backends.
use std::ffi::c_void;
use std::sync::{LazyLock, OnceLock};
use std::time::Instant;

/// Set once the camera suite is to be loaded (`XIAOHU_CAMERA_SUITE`, `victory::camera_suite`): the switches it
/// needs count as on from then where they say nothing themselves.
static CAMERA_SUITE: OnceLock<()> = OnceLock::new();

/// To be called before the first mod is loaded: the first look at one of the switches below fixes it for the run.
pub fn start_camera_suite() {
    let _ = CAMERA_SUITE.set(());
}

/// Whether one of the switches of the host API is on: `1`, or nothing said while the camera suite is loaded.
/// Not for the test switch, `XIAOHU_EDITOR_SCENE_PROBE`.
pub fn asked(name: &str) -> bool {
    said(std::env::var(name).ok().as_deref(), CAMERA_SUITE.get().is_some())
}

fn said(value: Option<&str>, suite: bool) -> bool {
    match value.map(str::trim) {
        None | Some("") => suite,
        Some(value) => value == "1",
    }
}

pub static ENABLED: LazyLock<bool> = LazyLock::new(|| asked("XIAOHU_MOD_HOST_API"));
pub static SCENE_ENABLED: LazyLock<bool> =
    LazyLock::new(|| *ENABLED && asked("XIAOHU_EDITOR_SCENE"));
pub static SCENE_PROBE_ENABLED: LazyLock<bool> = LazyLock::new(|| {
    *SCENE_ENABLED && std::env::var("XIAOHU_EDITOR_SCENE_PROBE").as_deref() == Ok("1")
});
pub static SCENE_POSE_ENABLED: LazyLock<bool> =
    LazyLock::new(|| *SCENE_ENABLED && asked("XIAOHU_EDITOR_SCENE_POSE"));
pub static SCENE_THEATRE_ENABLED: LazyLock<bool> =
    LazyLock::new(|| *SCENE_ENABLED && asked("XIAOHU_EDITOR_SCENE_THEATRE"));
pub static SCENE_CAPABILITIES: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);
/// Monotonic counter incremented on every `frame_game_state_ingame_tick_q` (`0x812620`) call.
pub static INGAME_TICK_COUNT: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
/// When a mod was last given a picture ([`timestamp_ns`]); 0: never.
pub static PICTURE_GIVEN_NS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

/// Parse helper used by unit tests to verify the gating switch invariant.
pub fn parse_scene_switches(
    mod_host_api: Option<&str>,
    editor_scene: Option<&str>,
    editor_scene_probe: Option<&str>,
) -> (bool, bool) {
    let host_on = mod_host_api.map(str::trim) == Some("1");
    let scene_on = host_on && editor_scene.map(str::trim) == Some("1");
    let probe_on = scene_on && editor_scene_probe.map(str::trim) == Some("1");
    (scene_on, probe_on)
}

/// Parse helper verifying `XIAOHU_EDITOR_SCENE_POSE=1` requires both host API and scene switches.
pub fn parse_scene_pose_switch(
    mod_host_api: Option<&str>,
    editor_scene: Option<&str>,
    editor_scene_pose: Option<&str>,
) -> bool {
    let (scene_on, _) = parse_scene_switches(mod_host_api, editor_scene, None);
    scene_on && editor_scene_pose.map(str::trim) == Some("1")
}

/// Parse helper for the opt-in theatre sub-switch (`XIAOHU_EDITOR_SCENE_THEATRE=1`).
pub fn parse_scene_theatre_switch(
    mod_host_api: Option<&str>,
    editor_scene: Option<&str>,
    editor_scene_theatre: Option<&str>,
) -> bool {
    let (scene_on, _) = parse_scene_switches(mod_host_api, editor_scene, None);
    scene_on && editor_scene_theatre.map(str::trim) == Some("1")
}
pub fn timestamp_ns() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

#[repr(C)]
pub struct Present {
    pub device: *mut c_void,
    pub queue: *mut c_void,
    pub back_buffer: *mut c_void,
    pub command_list: *mut c_void,
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub buffer_index: u32,
    pub frame: u64,
    pub timestamp_ns: u64,
}
#[repr(C)]
pub struct PresentV2 {
    pub size: u32,
    pub frame: Present,
    pub color_space: u32,
    pub reserved: u32,
    /// The depth picture of the frame shown (`PICTURE_DEPTH`), null without one.
    pub depth: *mut c_void,
    pub depth_width: u32,
    pub depth_height: u32,
    pub depth_near: f32,
    pub depth_far: f32,
    /// 1: inverted.
    pub depth_flags: u32,
    pub vertical_fov: f32,
    /// The title's own picture, for its shape inside the buffer.
    pub picture_width: u32,
    pub picture_height: u32,
}

/// The mod changes the whole picture: no frame is generated, which would lack it.
pub const PICTURE_CHANGED: u32 = 1 << 0;
/// The mod needs [`PresentV2::depth`].
pub const PICTURE_DEPTH: u32 = 1 << 1;
/// The mod films the picture: the layer's own frame counter and notices stay out of it.
pub const PICTURE_FILMED: u32 = 1 << 2;
/// Presents one call of [`picture_pass`] holds for.
const PICTURE_PASS_HOLDS: u32 = 6;
static PICTURE_CHANGES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static PICTURE_DEPTHS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static PICTURE_FILMS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// What a mod says of its pass over the picture (`xiaohu_picture_pass_v1`),
/// good for the next few presents. The flags understood.
pub fn picture_pass(flags: u32) -> u32 {
    use std::sync::atomic::Ordering::Relaxed;
    if flags & PICTURE_CHANGED != 0 {
        PICTURE_CHANGES.store(PICTURE_PASS_HOLDS, Relaxed);
    }
    if flags & PICTURE_DEPTH != 0 {
        PICTURE_DEPTHS.store(PICTURE_PASS_HOLDS, Relaxed);
    }
    if flags & PICTURE_FILMED != 0 {
        PICTURE_FILMS.store(PICTURE_PASS_HOLDS, Relaxed);
    }
    flags & (PICTURE_CHANGED | PICTURE_DEPTH | PICTURE_FILMED)
}
#[inline]
pub fn picture_changed() -> bool {
    PICTURE_CHANGES.load(std::sync::atomic::Ordering::Relaxed) != 0
}
#[inline]
pub fn picture_depth_wanted() -> bool {
    PICTURE_DEPTHS.load(std::sync::atomic::Ordering::Relaxed) != 0
}
#[inline]
pub fn picture_filmed() -> bool {
    PICTURE_FILMS.load(std::sync::atomic::Ordering::Relaxed) != 0
}
/// A present is being made: what a mod said holds for one less.
pub fn picture_pass_presented() {
    use std::sync::atomic::Ordering::Relaxed;
    for left in [&PICTURE_CHANGES, &PICTURE_DEPTHS, &PICTURE_FILMS] {
        if left.load(Relaxed) != 0 {
            let _ = left.fetch_update(Relaxed, Relaxed, |n| n.checked_sub(1));
        }
    }
}
#[cfg(test)]
#[test]
fn a_picture_pass_holds_for_a_few_presents_only() {
    assert_eq!(picture_pass(0), 0);
    assert!(!picture_changed() && !picture_depth_wanted());
    assert_eq!(picture_pass(PICTURE_DEPTH | 1 << 7), PICTURE_DEPTH);
    assert!(!picture_changed() && picture_depth_wanted());
    picture_pass_presented();
    picture_pass(PICTURE_CHANGED);
    for _ in 1..PICTURE_PASS_HOLDS {
        assert!(picture_changed() && picture_depth_wanted());
        picture_pass_presented();
    }
    assert!(picture_changed() && !picture_depth_wanted());
    picture_pass_presented();
    picture_pass_presented();
    assert!(!picture_changed() && !picture_depth_wanted());
    assert!(!picture_filmed());
    assert_eq!(picture_pass(PICTURE_FILMED), PICTURE_FILMED);
    assert!(picture_filmed() && !picture_changed());
    for _ in 0..PICTURE_PASS_HOLDS {
        picture_pass_presented();
    }
    assert!(!picture_filmed());
}
pub type PresentV2Fn = extern "C" fn(*const PresentV2);
pub static PRESENT_V2: Subscribers<PresentV2Fn> = Subscribers::new();
pub type ViewPose = [f32; 13];
pub fn valid_view_pose(p: &ViewPose) -> bool {
    p.iter().all(|x| x.is_finite())
        && (1.0..179.0).contains(&p[12])
        && (0..3).all(|i| {
            (0..3).all(|j| {
                let dot: f32 = (0..3).map(|k| p[i * 3 + k] * p[j * 3 + k]).sum();
                (dot - if i == j { 1.0 } else { 0.0 }).abs() < 0.002
            })
        })
        && (p[0] * (p[4] * p[8] - p[5] * p[7])
            + p[1] * (p[5] * p[6] - p[3] * p[8])
            + p[2] * (p[3] * p[7] - p[4] * p[6]))
            > 0.998
}

/// Set only after the optional title publisher has been installed successfully.
pub static TITLE_CAMERA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

thread_local! {
    static WITHOUT_UI: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub extern "C" fn present_without_title_ui() { WITHOUT_UI.set(true); }

pub type PreViewFn = extern "C" fn(u64, *mut ViewPose) -> i32;
pub static PRE_VIEW: Subscribers<PreViewFn> = Subscribers::new();
// Installed by the title owner. Zero revokes both the edit and its temporal history.
pub static VIEW_EPOCH: OnceLock<extern "C" fn() -> u64> = OnceLock::new();

pub type UpdateFn = extern "C" fn(u64, u32, u64);
pub static GAME_UPDATE: Subscribers<UpdateFn> = Subscribers::new();

pub fn begin_game_update() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    GAME_UPDATE.dispatch(id, 1, timestamp_ns());
    id
}
pub fn end_game_update(id: u64) {
    GAME_UPDATE.dispatch(id, 2, timestamp_ns());
}

pub type RetiredFn = extern "C" fn(u64, i32);
pub static RETIRED: Subscribers<RetiredFn> = Subscribers::new();

#[repr(C)]
pub struct Input {
    pub kind: u32,
    pub message: u32,
    pub hwnd: usize,
    pub wparam: usize,
    pub lparam: isize,
    pub pad: *const c_void,
}
#[repr(C)]
pub struct Audio {
    pub samples: *const c_void,
    pub frames: u32,
    pub rate: u32,
    pub channels: u16,
    pub block_align: u16,
    pub bits: u16,
    pub format: u16,
    pub timestamp_ns: u64,
}

pub const SCENE_CAP_ENTITY_CAPTURE: u32 = 1 << 0;
pub const SCENE_CAP_POSE_CAPTURE: u32 = 1 << 1;
pub const SCENE_CAP_PUPPET_PLAYBACK: u32 = 1 << 2;
pub const SCENE_CAP_POSE_OVERRIDE: u32 = 1 << 3;
pub const SCENE_CAP_WORLD_THEATRE: u32 = 1 << 4;
pub const SCENE_CAP_APPEARANCE: u32 = 1 << 5;
pub const SCENE_CAP_THEATRE_ISOLATION: u32 = 1 << 6;
pub const SCENE_CAP_VEHICLE_PAINT_EXT: u32 = 1 << 7;
pub const SCENE_CAP_CROWDS_AND_PROPS: u32 = 1 << 8;
pub const SCENE_CAP_DIRECTOR_QUERIES: u32 = 1 << 9;
pub const SCENE_CAP_PUPPET_ANIM: u32 = 1 << 10;
pub const SCENE_CAP_CALENDAR_RESTORE: u32 = 1 << 11;
pub const SCENE_CAP_PROP_PUPPETS: u32 = 1 << 12;
/// `anim_dict_exists`, `anim_list_dicts`, `anim_list_clips`.
pub const SCENE_CAP_ANIM_CATALOGUE: u32 = 1 << 13;

pub const ANIM_FLAG_LOOP: u32 = 1 << 0;
pub const ANIM_FLAG_HOLD_LAST_FRAME: u32 = 1 << 1;

pub const ANIM_STATE_REFUSED: i32 = -1;
pub const ANIM_STATE_NONE: i32 = 0;
pub const ANIM_STATE_LOADING: i32 = 1;
pub const ANIM_STATE_PLAYING: i32 = 2;
pub const ANIM_STATE_FINISHED: i32 = 3;

pub const ANIM_REFUSED_NO_SUCH_DICT: u32 = 1;
pub const ANIM_REFUSED_NO_SUCH_CLIP: u32 = 2;
pub const ANIM_REFUSED_LOAD_TIMEOUT: u32 = 3;
pub const ANIM_REFUSED_NOT_A_PERSON: u32 = 4;
pub const ANIM_REFUSED_IN_VEHICLE: u32 = 5;
pub const ANIM_REFUSED_ACTOR_GONE: u32 = 6;
pub const ANIM_REFUSED_TITLE: u32 = 7;
pub const ANIM_REFUSED_BAD_REQUEST: u32 = 8;
pub const ANIM_REFUSED_TOO_MANY: u32 = 9;
pub const ANIM_REFUSED_UNSUPPORTED: u32 = 10;

pub const ANIM_NAME_LEN: usize = 56;

/// One clip of the title for one person of a scene.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct AnimRequest {
    pub size: u32,
    pub dict_hash: u32,
    pub clip_hash: u32,
    pub flags: u32,
    pub blend_in_s: f32,
    pub blend_out_s: f32,
    pub rate: f32,
    pub start_phase: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct AnimStatus {
    pub size: u32,
    pub state: i32,
    pub refusal: u32,
    pub dict_hash: u32,
    pub clip_hash: u32,
    pub phase: f32,
    pub length_s: f32,
    pub reserved: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct AnimClipInfo {
    pub clip_hash: u32,
    pub length_s: f32,
    /// ASCII with a 0 at the end; empty when the title kept no name.
    pub name: [u8; ANIM_NAME_LEN],
}

const _: () = {
    assert!(size_of::<AnimRequest>() == 32);
    assert!(size_of::<AnimStatus>() == 32);
    assert!(size_of::<AnimClipInfo>() == 64);
};

pub const ACTOR_PED: u32 = 1;
pub const ACTOR_VEHICLE: u32 = 2;
pub const ACTOR_PROP: u32 = 3;

pub const SNAPSHOT_FLAG_HAS_CALENDAR: u32 = 1 << 0;
pub const SNAPSHOT_FLAG_HAS_WEATHER: u32 = 1 << 1;
pub const SNAPSHOT_FLAG_HAS_BONES_ACCUM: u32 = 1 << 2;
pub const SNAPSHOT_FLAG_HAS_BONES_LOCAL: u32 = 1 << 3;
pub const SNAPSHOT_FLAG_TRUNCATED: u32 = 1 << 4;
pub const SNAPSHOT_FLAG_HAS_BONE_LAYOUTS: u32 = 1 << 5;
pub const SNAPSHOT_FLAG_HAS_APPEARANCE: u32 = 1 << 6;
pub const SNAPSHOT_FLAG_HAS_VEHICLE_PAINT_EXT: u32 = 1 << 7;
pub const SNAPSHOT_FLAG_HAS_VEHICLE_WHEELS: u32 = 1 << 8;

pub const PUPPET_POSE_AUTO: u32 = 0;
pub const PUPPET_POSE_BONES_DUAL_BANK: u32 = 1 << 0;
pub const PUPPET_POSE_BONES_ACCUM_ONLY: u32 = 1 << 1;
/// Prop only: held by `parent_puppet_id` at `seat_or_slot` (`ATTACH_SLOT_*`);
/// `transform` is then relative to that bone.
pub const PUPPET_POSE_PROP_ATTACH: u32 = 1 << 2;
/// Vehicle only: `parent_puppet_id` holds how its wheels are. The lowest 16 bits: steering of the
/// front wheels, signed, 1/10000 radian, to the left. Then, with `PUPPET_POSE_WHEEL_RATES`, 12 bits
/// for each of the first four wheels: how fast it turns, signed, 1/10 radian a second, forward
/// positive.
pub const PUPPET_POSE_WHEELS: u32 = 1 << 3;
pub const PUPPET_POSE_WHEEL_RATES: u32 = 1 << 4;

pub const ATTACH_SLOT_RIGHT_HAND: i32 = 1;
pub const ATTACH_SLOT_LEFT_HAND: i32 = 2;
pub const ATTACH_SLOT_HEAD: i32 = 3;
pub const ATTACH_SLOT_CHEST: i32 = 4;
pub const ATTACH_SLOT_BODY: i32 = 5;

pub const ENTITY_FLAG_IS_LOCAL_PLAYER: u32 = 1 << 0;
pub const ENTITY_FLAG_IS_PUPPET: u32 = 1 << 1;
pub const ENTITY_FLAG_HAS_OUTFIT: u32 = 1 << 2;
pub const ENTITY_FLAG_HAS_LIGHTS: u32 = 1 << 3;
/// A bird, a fish, a dog: the title keeps them among its people.
pub const ENTITY_FLAG_IS_ANIMAL: u32 = 1 << 4;

pub const PUPPET_DESC_CLONE_PLAYER: u32 = 1 << 0;
pub const PUPPET_DESC_APPLY_OUTFIT: u32 = 1 << 1;
/// Prop only: hide the live object of the same model at `initial` for the lease.
pub const PUPPET_DESC_HIDE_LIVE_TWIN: u32 = 1 << 2;

pub const THEATRE_FLAG_SAVE_GATE: u32 = 1 << 0;
pub const THEATRE_FLAG_PAUSE_SCRIPTS: u32 = 1 << 1;
pub const THEATRE_FLAG_ZERO_DENSITY: u32 = 1 << 2;
pub const THEATRE_FLAG_HIDE_PLAYER: u32 = 1 << 3;
pub const THEATRE_FLAG_SUPPRESS_SPAWNS: u32 = 1 << 4;
pub const THEATRE_FLAG_FREEZE_AMBIENT: u32 = 1 << 5;
pub const THEATRE_FLAG_CLEAR_AMBIENT: u32 = 1 << 6;

pub const APPEAR_FLAG_HAS_PAINT: u32 = 1 << 0;
pub const APPEAR_FLAG_HAS_DIRT: u32 = 1 << 1;
pub const APPEAR_FLAG_HAS_DOORS: u32 = 1 << 2;
pub const APPEAR_FLAG_HAS_LIGHTS: u32 = 1 << 3;
pub const APPEAR_FLAG_HAS_TYRES: u32 = 1 << 4;
pub const APPEAR_FLAG_HAS_PED_OUTFIT: u32 = 1 << 5;

pub const VEHICLE_PAINT_MAX_MODS: usize = 24;
pub const PAINT_EXT_FLAG_HAS_PALETTE: u32 = 1 << 0;
pub const PAINT_EXT_FLAG_HAS_TINT_VECS: u32 = 1 << 1;
pub const PAINT_EXT_FLAG_HAS_LIVERY: u32 = 1 << 2;
pub const PAINT_EXT_FLAG_HAS_PRESET: u32 = 1 << 3;
pub const PAINT_EXT_FLAG_HAS_MODS: u32 = 1 << 4;
pub const PAINT_EXT_FLAG_HAS_SEED: u32 = 1 << 5;

pub const VEHICLE_WHEEL_MAX: usize = 8;
pub const WHEEL_FLAG_HAS_STEER: u8 = 1 << 0;
pub const WHEEL_FLAG_HAS_SPIN: u8 = 1 << 1;
/// `spin_rad` holds how fast each wheel turns, not how far it has: `pi + rate * WHEEL_RATE_SCALE`
/// (radians a second, forward positive), always well inside one turn, so that whoever blends two
/// samples of an angle blends these rightly, too. Without this flag `spin_rad` says nothing: until
/// 27 Dec 2026 it was read where the title keeps something else.
pub const WHEEL_FLAG_SPIN_IS_RATE: u8 = 1 << 2;
pub const WHEEL_RATE_SCALE: f32 = std::f32::consts::PI / 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct VehiclePaintExt {
    pub paint_flags: u32,
    pub color_combo_idx: u8,
    pub paint_byte0: u8,
    pub paint_byte2: u8,
    pub livery_index: i8,
    pub entity_seed: u16,
    pub mod_count: u8,
    pub color_combo_count: u8,
    pub variation_seed: u32,
    pub palette_row_idx: u32,
    pub kit_hash: u32,
    pub preset_hash: u32,
    pub tint_scalar: f32,
    pub tint_vec_a: [f32; 3],
    pub tint_vec_b: [f32; 3],
    pub livery_blend: f32,
    pub reserved: u32,
    pub mod_hashes: [u32; VEHICLE_PAINT_MAX_MODS],
}

impl Default for VehiclePaintExt {
    fn default() -> Self {
        Self {
            paint_flags: 0,
            color_combo_idx: 0,
            paint_byte0: 0,
            paint_byte2: 0,
            livery_index: -1,
            entity_seed: 0,
            mod_count: 0,
            color_combo_count: 0,
            variation_seed: 0,
            palette_row_idx: 0,
            kit_hash: 0,
            preset_hash: 0,
            tint_scalar: 0.0,
            tint_vec_a: [0.0; 3],
            tint_vec_b: [0.0; 3],
            livery_blend: 0.0,
            reserved: 0,
            mod_hashes: [0; VEHICLE_PAINT_MAX_MODS],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct VehicleWheelState {
    pub wheel_count: u8,
    pub wheel_flags: u8,
    pub reserved: u16,
    pub steer_rad: [f32; VEHICLE_WHEEL_MAX],
    pub spin_rad: [f32; VEHICLE_WHEEL_MAX],
    pub angular_vel: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct EntityAppearance {
    pub appear_flags: u32,
    pub primary_color: u8,
    pub secondary_color: u8,
    pub lights_byte: u8,
    pub door_present_mask: u8,
    pub custom_color_rgba: u32,
    pub dirt_level: f32,
    pub door_open_ratios: [f32; 6],
    pub tyre_burst_flags: u32,
    pub ped_outfit_id: u32,
}

/// A mission is on: no scene then.
pub const SCENE_ENTER_IN_MISSION: i32 = -2;
pub const SCENE_ENTER_NOT_READY: i32 = -1;
pub const SCENE_ENTER_REFUSED: i32 = 0;
pub const SCENE_ENTER_OK: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct SceneTransform {
    pub axes: [[f32; 3]; 3],
    pub pos: [f32; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct BoneQts {
    pub quat: [f32; 4],
    pub trans: [f32; 3],
    pub pad0: f32,
    pub scale: [f32; 3],
    pub pad1: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct EntitySample {
    pub stable_id: u64,
    pub model_hash: u64,
    pub kind: u32,
    pub outfit_or_flags: u32,
    pub parent_id: u64,
    pub seat_or_slot: i32,
    pub bone_count: u32,
    pub bone_offset: u32,
    pub entity_flags: u32,
    pub transform: SceneTransform,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct SceneSnapshot {
    pub size: u32,
    pub flags: u32,
    pub session_epoch: u64,
    pub tick_id: u64,
    pub timestamp_ns: u64,
    pub calendar: [i32; 8],
    pub weather_from: u32,
    pub weather_to: u32,
    pub weather_blend: f32,
    pub entity_count: u32,
    pub entities: *const EntitySample,
    pub bone_count: u32,
    pub bones: *const BoneQts,
    pub entity_bone_layouts: *const u64,
    pub appearance_count: u32,
    pub reserved_appearance: u32,
    pub appearances: *const EntityAppearance,
    pub vehicle_paints: *const VehiclePaintExt,
    pub vehicle_wheels: *const VehicleWheelState,
    pub capture_cost_us: u32,
    pub prop_count: u16,
    pub parked_vehicle_count: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct PuppetDesc {
    pub size: u32,
    pub kind: u32,
    pub model_hash: u64,
    pub outfit_or_flags: u32,
    pub desc_flags: u32,
    pub initial: SceneTransform,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct PuppetPose {
    pub puppet_id: u64,
    pub visible: u32,
    pub bone_count: u32,
    pub transform: SceneTransform,
    pub bones: *const BoneQts,
    pub parent_puppet_id: u64,
    pub seat_or_slot: i32,
    pub pose_flags: u32,
}

pub type SceneCaptureFn = extern "C" fn(*const SceneSnapshot);
pub static SCENE_CAPTURE: Subscribers<SceneCaptureFn> = Subscribers::new();
/// Host hook invoked whenever a mod module is quarantined or unregisters all callbacks.
pub static SCENE_OWNER_RELEASE: OnceLock<fn(usize)> = OnceLock::new();

mod guard;
pub use guard::{
    INPUT_FREES_POINTER, PRESENT_REGISTRATION, Subscribers, current_mod_owner_address, holds_mod_clock,
    in_mod_callback,
    mod_clock_command, mod_owner_disabled, report_mod_callback_panic, reset_mod_clock,
    set_mod_clock, set_mod_clock_from,
};
pub type PresentFn = extern "C" fn(*const Present);
pub type InputFn = extern "C" fn(*const Input) -> i32;
pub type AudioFn = extern "C" fn(*const Audio);
pub static PRESENT: Subscribers<PresentFn> = Subscribers::new();
pub static INPUT: Subscribers<InputFn> = Subscribers::new();
pub static AUDIO: Subscribers<AudioFn> = Subscribers::new();

/// A film of the bench (`slow=` of `XIAOHU_TEST_SCENE`): the pad is the title's even while an
/// editor's free camera is on, and a Director scene leaves the player and the world as they are.
pub static BENCH_FILM: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// How often the editor has asked for another camera: once for each picture of a frozen shot's film.
pub static EDITOR_POSES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// In such a film: the left trigger was pulled, the player takes aim.
pub static BENCH_AIMS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub type SubmittedFn = extern "C" fn(u64, *mut c_void);
pub static SUBMITTED: Subscribers<SubmittedFn> = Subscribers::new();

// Public Win64 layout must agree with include/xiaohu_mod_api.h .. xiaohu_mod_api_v4.h.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<Present>() == 64 && std::mem::offset_of!(Present, timestamp_ns) == 56);
    assert!(size_of::<Audio>() == 32 && std::mem::offset_of!(Audio, timestamp_ns) == 24);
    assert!(size_of::<Input>() == 40 && std::mem::offset_of!(Input, pad) == 32);
    assert!(size_of::<SceneTransform>() == 48);
    assert!(std::mem::offset_of!(SceneTransform, pos) == 36);
    assert!(size_of::<BoneQts>() == 48);
    assert!(std::mem::offset_of!(BoneQts, trans) == 16);
    assert!(std::mem::offset_of!(BoneQts, scale) == 32);
    assert!(size_of::<EntitySample>() == 96);
    assert!(std::mem::offset_of!(EntitySample, model_hash) == 8);
    assert!(std::mem::offset_of!(EntitySample, kind) == 16);
    assert!(std::mem::offset_of!(EntitySample, outfit_or_flags) == 20);
    assert!(std::mem::offset_of!(EntitySample, parent_id) == 24);
    assert!(std::mem::offset_of!(EntitySample, seat_or_slot) == 32);
    assert!(std::mem::offset_of!(EntitySample, bone_count) == 36);
    assert!(std::mem::offset_of!(EntitySample, bone_offset) == 40);
    assert!(std::mem::offset_of!(EntitySample, entity_flags) == 44);
    assert!(std::mem::offset_of!(EntitySample, transform) == 48);
    assert!(size_of::<EntityAppearance>() == 48);
    assert!(std::mem::offset_of!(EntityAppearance, custom_color_rgba) == 8);
    assert!(std::mem::offset_of!(EntityAppearance, dirt_level) == 12);
    assert!(std::mem::offset_of!(EntityAppearance, door_open_ratios) == 16);
    assert!(std::mem::offset_of!(EntityAppearance, tyre_burst_flags) == 40);
    assert!(std::mem::offset_of!(EntityAppearance, ped_outfit_id) == 44);
    assert!(size_of::<VehiclePaintExt>() == 160);
    assert!(std::mem::offset_of!(VehiclePaintExt, color_combo_idx) == 4);
    assert!(std::mem::offset_of!(VehiclePaintExt, entity_seed) == 8);
    assert!(std::mem::offset_of!(VehiclePaintExt, variation_seed) == 12);
    assert!(std::mem::offset_of!(VehiclePaintExt, tint_scalar) == 28);
    assert!(std::mem::offset_of!(VehiclePaintExt, tint_vec_a) == 32);
    assert!(std::mem::offset_of!(VehiclePaintExt, tint_vec_b) == 44);
    assert!(std::mem::offset_of!(VehiclePaintExt, livery_blend) == 56);
    assert!(std::mem::offset_of!(VehiclePaintExt, mod_hashes) == 64);
    assert!(size_of::<VehicleWheelState>() == 72);
    assert!(std::mem::offset_of!(VehicleWheelState, steer_rad) == 4);
    assert!(std::mem::offset_of!(VehicleWheelState, spin_rad) == 36);
    assert!(std::mem::offset_of!(VehicleWheelState, angular_vel) == 68);
    assert!(size_of::<SceneSnapshot>() == 152);
    assert!(std::mem::offset_of!(SceneSnapshot, session_epoch) == 8);
    assert!(std::mem::offset_of!(SceneSnapshot, calendar) == 32);
    assert!(std::mem::offset_of!(SceneSnapshot, weather_from) == 64);
    assert!(std::mem::offset_of!(SceneSnapshot, entity_count) == 76);
    assert!(std::mem::offset_of!(SceneSnapshot, entities) == 80);
    assert!(std::mem::offset_of!(SceneSnapshot, bone_count) == 88);
    assert!(std::mem::offset_of!(SceneSnapshot, bones) == 96);
    assert!(std::mem::offset_of!(SceneSnapshot, entity_bone_layouts) == 104);
    assert!(std::mem::offset_of!(SceneSnapshot, appearance_count) == 112);
    assert!(std::mem::offset_of!(SceneSnapshot, reserved_appearance) == 116);
    assert!(std::mem::offset_of!(SceneSnapshot, appearances) == 120);
    assert!(std::mem::offset_of!(SceneSnapshot, vehicle_paints) == 128);
    assert!(std::mem::offset_of!(SceneSnapshot, vehicle_wheels) == 136);
    assert!(std::mem::offset_of!(SceneSnapshot, capture_cost_us) == 144);
    assert!(std::mem::offset_of!(SceneSnapshot, prop_count) == 148);
    assert!(std::mem::offset_of!(SceneSnapshot, parked_vehicle_count) == 150);
    assert!(size_of::<PuppetDesc>() == 72);
    assert!(std::mem::offset_of!(PuppetDesc, model_hash) == 8);
    assert!(std::mem::offset_of!(PuppetDesc, desc_flags) == 20);
    assert!(std::mem::offset_of!(PuppetDesc, initial) == 24);
    assert!(size_of::<PuppetPose>() == 88);
    assert!(std::mem::offset_of!(PuppetPose, transform) == 16);
    assert!(std::mem::offset_of!(PuppetPose, bones) == 64);
    assert!(std::mem::offset_of!(PuppetPose, parent_puppet_id) == 72);
    assert!(std::mem::offset_of!(PuppetPose, seat_or_slot) == 80);
    assert!(std::mem::offset_of!(PuppetPose, pose_flags) == 84);
};

#[cfg(test)]
mod tests {
    use super::Subscribers;

    #[test]
    fn the_camera_suite_speaks_for_the_switches_that_say_nothing() {
        for (value, alone, with_suite) in [
            (None, false, true),
            (Some(""), false, true),
            (Some("1"), true, true),
            (Some("1 "), true, true),
            (Some("0"), false, false),
            (Some("on"), false, false),
        ] {
            assert_eq!(super::said(value, false), alone, "{value:?}");
            assert_eq!(super::said(value, true), with_suite, "{value:?} with the suite");
        }
    }

    #[test]
    fn update_orders_and_pairs_nested_calls() {
        use std::sync::Mutex;
        static EVENTS: Mutex<Vec<(u64, u32, u64)>> = Mutex::new(Vec::new());
        extern "C" fn observe(id: u64, phase: u32, time: u64) {
            EVENTS.lock().unwrap().push((id, phase, time));
        }
        super::GAME_UPDATE.insert(observe, None);
        let outer = super::begin_game_update();
        let inner = super::begin_game_update();
        super::end_game_update(inner);
        super::end_game_update(outer);
        assert_eq!(super::GAME_UPDATE.unregister(observe as super::UpdateFn as usize), 1);
        let events = EVENTS.lock().unwrap();
        assert!(inner > outer);
        assert_eq!(events.iter().map(|&(id, phase, _)| (id, phase)).collect::<Vec<_>>(),
                   [(outer, 1), (inner, 1), (inner, 2), (outer, 2)]);
        assert!(events.windows(2).all(|w| w[0].2 <= w[1].2));
    }

    #[test]
    fn concurrent_subscribers_are_published_once_and_stop_at_capacity() {
        let subscribers = Subscribers::new();
        assert_eq!(Subscribers::<super::InputFn>::new().register(None), 0);
        std::thread::scope(|scope| {
            for id in 0..16 {
                let registry = &subscribers;
                scope.spawn(move || assert_eq!(registry.insert(id, None), 1));
            }
        });
        let mut received: Vec<_> = subscribers.entries().iter().map(|s| s.callback).collect();
        received.sort_unstable();
        assert_eq!(received, (0..16).collect::<Vec<_>>());
        assert_eq!(subscribers.insert(17, None), 0);
    }

    #[test]
    fn scene_switches_require_mod_host_api_and_default_off() {
        assert_eq!(super::parse_scene_switches(None, None, None), (false, false));
        assert_eq!(super::parse_scene_switches(None, Some("1"), Some("1")), (false, false));
        assert_eq!(super::parse_scene_switches(Some("0"), Some("1"), Some("1")), (false, false));
        assert_eq!(super::parse_scene_switches(Some("1"), None, Some("1")), (false, false));
        assert_eq!(super::parse_scene_switches(Some("1"), Some("0"), Some("1")), (false, false));
        assert_eq!(super::parse_scene_switches(Some("1"), Some("1"), None), (true, false));
        assert_eq!(super::parse_scene_switches(Some("1"), Some("1"), Some("0")), (true, false));
        assert_eq!(super::parse_scene_switches(Some("1"), Some("1"), Some("1")), (true, true));
        assert!(!super::parse_scene_pose_switch(None, Some("1"), Some("1")));
        assert!(!super::parse_scene_pose_switch(Some("1"), None, Some("1")));
        assert!(!super::parse_scene_pose_switch(Some("1"), Some("0"), Some("1")));
        assert!(!super::parse_scene_pose_switch(Some("1"), Some("1"), None));
        assert!(!super::parse_scene_pose_switch(Some("1"), Some("1"), Some("0")));
        assert!(super::parse_scene_pose_switch(Some("1"), Some("1"), Some("1")));
        assert!(!super::parse_scene_theatre_switch(None, None, None));
        assert!(!super::parse_scene_theatre_switch(None, Some("1"), Some("1")));
        assert!(!super::parse_scene_theatre_switch(Some("1"), None, Some("1")));
        assert!(!super::parse_scene_theatre_switch(Some("1"), Some("1"), None));
        assert!(!super::parse_scene_theatre_switch(Some("1"), Some("1"), Some("0")));
        assert!(super::parse_scene_theatre_switch(Some("1"), Some("1"), Some("1")));
    }
}
