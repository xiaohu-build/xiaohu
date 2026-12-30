#include <windows.h>
#include "../../../include/xiaohu_mod_api_v4.h"

#ifdef _WIN64
#define XIAOHU_C_ASSERT(name, cond) typedef char xiaohu_c_assert_##name[(cond) ? 1 : -1]
XIAOHU_C_ASSERT(present_v2_size, sizeof(XiaohuPresentV2) == 120);
XIAOHU_C_ASSERT(present_v2_depth, offsetof(XiaohuPresentV2, depth) == 80);
XIAOHU_C_ASSERT(present_v2_picture, offsetof(XiaohuPresentV2, picture_width) == 112);
XIAOHU_C_ASSERT(transform_size, sizeof(XiaohuTransform) == 48);
XIAOHU_C_ASSERT(bone_qts_size, sizeof(XiaohuBoneQts) == 48);
XIAOHU_C_ASSERT(entity_sample_size, sizeof(XiaohuEntitySample) == 96);
XIAOHU_C_ASSERT(entity_sample_transform, offsetof(XiaohuEntitySample, transform) == 48);
XIAOHU_C_ASSERT(entity_appearance_size, sizeof(XiaohuEntityAppearance) == 48);
XIAOHU_C_ASSERT(entity_appearance_doors, offsetof(XiaohuEntityAppearance, door_open_ratios) == 16);
XIAOHU_C_ASSERT(entity_appearance_tyres, offsetof(XiaohuEntityAppearance, tyre_burst_flags) == 40);
XIAOHU_C_ASSERT(entity_appearance_outfit, offsetof(XiaohuEntityAppearance, ped_outfit_id) == 44);
XIAOHU_C_ASSERT(veh_paint_ext_size, sizeof(XiaohuVehiclePaintExt) == 160);
XIAOHU_C_ASSERT(veh_paint_ext_combo, offsetof(XiaohuVehiclePaintExt, color_combo_idx) == 4);
XIAOHU_C_ASSERT(veh_paint_ext_seed, offsetof(XiaohuVehiclePaintExt, entity_seed) == 8);
XIAOHU_C_ASSERT(veh_paint_ext_var_seed, offsetof(XiaohuVehiclePaintExt, variation_seed) == 12);
XIAOHU_C_ASSERT(veh_paint_ext_tint_s, offsetof(XiaohuVehiclePaintExt, tint_scalar) == 28);
XIAOHU_C_ASSERT(veh_paint_ext_tint_a, offsetof(XiaohuVehiclePaintExt, tint_vec_a) == 32);
XIAOHU_C_ASSERT(veh_paint_ext_tint_b, offsetof(XiaohuVehiclePaintExt, tint_vec_b) == 44);
XIAOHU_C_ASSERT(veh_paint_ext_livery_b, offsetof(XiaohuVehiclePaintExt, livery_blend) == 56);
XIAOHU_C_ASSERT(veh_paint_ext_mods, offsetof(XiaohuVehiclePaintExt, mod_hashes) == 64);
XIAOHU_C_ASSERT(veh_wheel_size, sizeof(XiaohuVehicleWheelState) == 72);
XIAOHU_C_ASSERT(veh_wheel_steer, offsetof(XiaohuVehicleWheelState, steer_rad) == 4);
XIAOHU_C_ASSERT(veh_wheel_spin, offsetof(XiaohuVehicleWheelState, spin_rad) == 36);
XIAOHU_C_ASSERT(veh_wheel_angvel, offsetof(XiaohuVehicleWheelState, angular_vel) == 68);
XIAOHU_C_ASSERT(scene_snapshot_size, sizeof(XiaohuSceneSnapshot) == 152);
XIAOHU_C_ASSERT(scene_snapshot_entities, offsetof(XiaohuSceneSnapshot, entities) == 80);
XIAOHU_C_ASSERT(scene_snapshot_bones, offsetof(XiaohuSceneSnapshot, bones) == 96);
XIAOHU_C_ASSERT(scene_snapshot_bone_layouts, offsetof(XiaohuSceneSnapshot, entity_bone_layouts) == 104);
XIAOHU_C_ASSERT(scene_snapshot_appear_cnt, offsetof(XiaohuSceneSnapshot, appearance_count) == 112);
XIAOHU_C_ASSERT(scene_snapshot_appear_res, offsetof(XiaohuSceneSnapshot, reserved_appearance) == 116);
XIAOHU_C_ASSERT(scene_snapshot_appearances, offsetof(XiaohuSceneSnapshot, appearances) == 120);
XIAOHU_C_ASSERT(scene_snapshot_veh_paints, offsetof(XiaohuSceneSnapshot, vehicle_paints) == 128);
XIAOHU_C_ASSERT(scene_snapshot_veh_wheels, offsetof(XiaohuSceneSnapshot, vehicle_wheels) == 136);
XIAOHU_C_ASSERT(scene_snapshot_cap_cost, offsetof(XiaohuSceneSnapshot, capture_cost_us) == 144);
XIAOHU_C_ASSERT(scene_snapshot_prop_cnt, offsetof(XiaohuSceneSnapshot, prop_count) == 148);
XIAOHU_C_ASSERT(scene_snapshot_parked_cnt, offsetof(XiaohuSceneSnapshot, parked_vehicle_count) == 150);
XIAOHU_C_ASSERT(puppet_desc_size, sizeof(XiaohuPuppetDesc) == 72);
XIAOHU_C_ASSERT(puppet_desc_initial, offsetof(XiaohuPuppetDesc, initial) == 24);
XIAOHU_C_ASSERT(puppet_pose_size, sizeof(XiaohuPuppetPose) == 88);
XIAOHU_C_ASSERT(puppet_pose_bones, offsetof(XiaohuPuppetPose, bones) == 64);
XIAOHU_C_ASSERT(puppet_pose_parent, offsetof(XiaohuPuppetPose, parent_puppet_id) == 72);
XIAOHU_C_ASSERT(api_v4_size, sizeof(XiaohuModApiV4) == 312);
XIAOHU_C_ASSERT(api_v4_caps, offsetof(XiaohuModApiV4, scene_capabilities) == 144);
XIAOHU_C_ASSERT(api_v4_capture, offsetof(XiaohuModApiV4, on_scene_capture) == 152);
XIAOHU_C_ASSERT(api_v4_apply, offsetof(XiaohuModApiV4, scene_apply_frame) == 200);
XIAOHU_C_ASSERT(api_v4_appear, offsetof(XiaohuModApiV4, puppet_set_appearance) == 208);
XIAOHU_C_ASSERT(api_v4_paint_ext, offsetof(XiaohuModApiV4, puppet_set_vehicle_paint) == 216);
XIAOHU_C_ASSERT(api_v4_model_valid, offsetof(XiaohuModApiV4, query_model_valid) == 224);
XIAOHU_C_ASSERT(api_v4_weather_list, offsetof(XiaohuModApiV4, list_weather_hashes) == 232);
XIAOHU_C_ASSERT(api_v4_play_anim, offsetof(XiaohuModApiV4, puppet_play_anim) == 240);
XIAOHU_C_ASSERT(api_v4_snap, offsetof(XiaohuModApiV4, puppet_snap_to_ground) == 248);
XIAOHU_C_ASSERT(api_v4_play_clip, offsetof(XiaohuModApiV4, puppet_play_clip) == 264);
XIAOHU_C_ASSERT(api_v4_stop_clip, offsetof(XiaohuModApiV4, puppet_stop_clip) == 272);
XIAOHU_C_ASSERT(api_v4_clip_status, offsetof(XiaohuModApiV4, puppet_clip_status) == 280);
XIAOHU_C_ASSERT(api_v4_anim_dict, offsetof(XiaohuModApiV4, anim_dict_exists) == 288);
XIAOHU_C_ASSERT(api_v4_anim_dicts, offsetof(XiaohuModApiV4, anim_list_dicts) == 296);
XIAOHU_C_ASSERT(api_v4_anim_clips, offsetof(XiaohuModApiV4, anim_list_clips) == 304);
XIAOHU_C_ASSERT(anim_request_size, sizeof(XiaohuAnimRequest) == 32);
XIAOHU_C_ASSERT(anim_status_size, sizeof(XiaohuAnimStatus) == 32);
XIAOHU_C_ASSERT(anim_clip_size, sizeof(XiaohuAnimClipInfo) == 64);
#endif

/* Resolve ownership once during registration. The v1 lifetime rule prohibits
   unloading a registered DLL. Handles therefore identify it across events. */
uintptr_t xiaohu_callback_module(uintptr_t address) {
    HMODULE module = NULL;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS |
                            GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                            (LPCWSTR)address, &module))
        return 0;
    return (uintptr_t)module;
}

/* Keep the protected call entirely in native code. Do not swallow debugger
   traps, stack overflow, language runtime exceptions or fail-fast signals. */
static LONG filter_fault(DWORD code) {
    switch (code) {
    case EXCEPTION_ACCESS_VIOLATION:
    case EXCEPTION_IN_PAGE_ERROR:
    case EXCEPTION_ILLEGAL_INSTRUCTION:
    case EXCEPTION_INT_DIVIDE_BY_ZERO:
    case EXCEPTION_INT_OVERFLOW:
        return EXCEPTION_EXECUTE_HANDLER;
    default:
        return EXCEPTION_CONTINUE_SEARCH;
    }
}

#define GUARDED(call) \
    __try { call; return 0; } \
    __except (filter_fault(GetExceptionCode())) { return GetExceptionCode(); }

DWORD xiaohu_guard_present(XiaohuPresentCallback cb, const XiaohuPresent *event) {
    GUARDED(cb(event))
}
DWORD xiaohu_guard_audio(XiaohuAudioCallback cb, const XiaohuAudio *event) {
    GUARDED(cb(event))
}
DWORD xiaohu_guard_input(XiaohuInputCallback cb, const XiaohuInput *event, int32_t *consumed) {
    GUARDED(*consumed = cb(event))
}
DWORD xiaohu_guard_submitted(void (*cb)(uint64_t, void *), uint64_t frame, void *queue) {
    GUARDED(cb(frame, queue))
}

DWORD xiaohu_guard_present_v2(XiaohuPresentCallbackV2 cb, const XiaohuPresentV2 *event) {
    GUARDED(cb(event))
}
DWORD xiaohu_guard_view(XiaohuPreViewCallback cb, uint64_t frame, XiaohuViewPose *pose, int32_t *edited) {
    GUARDED(*edited = cb(frame, pose))
}
DWORD xiaohu_guard_update(XiaohuGameUpdateCallback cb, uint64_t id, uint32_t phase, uint64_t timestamp) {
    GUARDED(cb(id, phase, timestamp))
}
DWORD xiaohu_guard_retired(XiaohuRetiredCallback cb, uint64_t frame, int32_t success) {
    GUARDED(cb(frame, success))
}
DWORD xiaohu_guard_scene_capture(XiaohuSceneCaptureCallback cb, const XiaohuSceneSnapshot *snapshot) {
    GUARDED(cb(snapshot))
}
