//! Android-only JNI & Google Oboe low-latency audio stream bindings exposing
//! 100% of OpenSynth's DSP, 373 presets, 28 modules, cables, macros, and 60 FPS scope.

use std::sync::{Arc, Mutex, OnceLock};

use jni::objects::{JClass, JFloatArray, JString};
use jni::sys::{jboolean, jfloat, jint, jstring};
use jni::JNIEnv;
use oboe::{
    AudioOutputCallback, AudioOutputStreamSafe, AudioStream, AudioStreamAsync, AudioStreamBuilder,
    DataCallbackResult, Output, PerformanceMode, SharingMode, Stereo,
};

use crate::bridge::AndroidSynthBridge;

struct OboeCallback {
    bridge: Arc<Mutex<AndroidSynthBridge>>,
}

impl AudioOutputCallback for OboeCallback {
    type FrameType = (f32, Stereo);

    fn on_audio_ready(
        &mut self,
        _stream: &mut dyn AudioOutputStreamSafe,
        frames: &mut [(f32, f32)],
    ) -> DataCallbackResult {
        if let Ok(mut b) = self.bridge.try_lock() {
            let mut flat = [0.0f32; 256];
            let mut offset = 0;
            while offset < frames.len() {
                let chunk = (frames.len() - offset).min(128);
                b.render_interleaved_f32(&mut flat[..chunk * 2]);
                for i in 0..chunk {
                    frames[offset + i] = (flat[i * 2], flat[i * 2 + 1]);
                }
                offset += chunk;
            }
        }
        DataCallbackResult::Continue
    }
}

struct GlobalRuntime {
    bridge: Arc<Mutex<AndroidSynthBridge>>,
    stream: Mutex<Option<AudioStreamAsync<Output, OboeCallback>>>,
}

static RUNTIME: OnceLock<GlobalRuntime> = OnceLock::new();

fn runtime() -> &'static GlobalRuntime {
    RUNTIME.get_or_init(|| GlobalRuntime {
        bridge: Arc::new(Mutex::new(AndroidSynthBridge::new(48_000.0))),
        stream: Mutex::new(None),
    })
}

fn to_jstring(env: &JNIEnv, s: &str) -> jstring {
    env.new_string(s)
        .map(|js| js.into_raw())
        .unwrap_or(core::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_initAudio(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    let rt = runtime();
    let cb = OboeCallback {
        bridge: Arc::clone(&rt.bridge),
    };
    let res = AudioStreamBuilder::default()
        .set_performance_mode(PerformanceMode::LowLatency)
        .set_sharing_mode(SharingMode::Shared)
        .set_format::<f32>()
        .set_channel_count::<Stereo>()
        .set_sample_rate(48_000)
        .set_callback(cb)
        .open_stream();

    match res {
        Ok(mut stream) => {
            if stream.start().is_ok() {
                *rt.stream.lock().unwrap() = Some(stream);
                1
            } else {
                0
            }
        }
        Err(_) => 0,
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_stopAudio(
    _env: JNIEnv,
    _class: JClass,
) {
    let rt = runtime();
    if let Some(mut s) = rt.stream.lock().unwrap().take() {
        let _ = s.stop();
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_getPresetCount(
    _env: JNIEnv,
    _class: JClass,
) -> jint {
    runtime().bridge.lock().unwrap().preset_count() as jint
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_getPresetName(
    env: JNIEnv,
    _class: JClass,
    index: jint,
) -> jstring {
    let name = runtime()
        .bridge
        .lock()
        .unwrap()
        .preset_name(index.max(0) as usize)
        .to_string();
    to_jstring(&env, &name)
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_loadPresetIndex(
    _env: JNIEnv,
    _class: JClass,
    index: jint,
) -> jboolean {
    if runtime()
        .bridge
        .lock()
        .unwrap()
        .load_preset_index(index.max(0) as usize)
        .is_ok()
    {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_getCurrentPresetJson(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let json = runtime().bridge.lock().unwrap().current_preset_json();
    to_jstring(&env, &json)
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_getModuleCatalogJson(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let json = AndroidSynthBridge::module_catalog_json();
    to_jstring(&env, &json)
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_insertModule(
    mut env: JNIEnv,
    _class: JClass,
    kind_name: JString,
) -> jint {
    let Ok(text) = env.get_string(&kind_name) else {
        return -1;
    };
    let s: String = text.into();
    runtime()
        .bridge
        .lock()
        .unwrap()
        .insert_module(&s)
        .map(|id| id as jint)
        .unwrap_or(-1)
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_removeModule(
    _env: JNIEnv,
    _class: JClass,
    node_id: jint,
) -> jboolean {
    if runtime()
        .bridge
        .lock()
        .unwrap()
        .remove_module(node_id as u16)
        .is_ok()
    {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_connectCable(
    _env: JNIEnv,
    _class: JClass,
    from_node: jint,
    from_port: jint,
    to_node: jint,
    to_port: jint,
    amount: jfloat,
) -> jboolean {
    if runtime()
        .bridge
        .lock()
        .unwrap()
        .connect_cable(
            from_node as u16,
            from_port as u8,
            to_node as u16,
            to_port as u8,
            amount,
        )
        .is_ok()
    {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_disconnectCable(
    _env: JNIEnv,
    _class: JClass,
    from_node: jint,
    from_port: jint,
    to_node: jint,
    to_port: jint,
) -> jboolean {
    if runtime()
        .bridge
        .lock()
        .unwrap()
        .disconnect_cable(
            from_node as u16,
            from_port as u8,
            to_node as u16,
            to_port as u8,
        )
        .is_ok()
    {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_loadPresetJson(
    mut env: JNIEnv,
    _class: JClass,
    json: JString,
) -> jboolean {
    let Ok(text) = env.get_string(&json) else {
        return 0;
    };
    let s: String = text.into();
    if runtime().bridge.lock().unwrap().load_preset_json(&s).is_ok() {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_noteOnMidi(
    _env: JNIEnv,
    _class: JClass,
    note_id: jint,
    midi_note: jfloat,
    velocity: jfloat,
) {
    runtime()
        .bridge
        .lock()
        .unwrap()
        .note_on_midi(note_id as u32, midi_note, velocity);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_updateNoteExpression(
    _env: JNIEnv,
    _class: JClass,
    note_id: jint,
    pitch_bend_semi: jfloat,
    slide_y: jfloat,
    pressure_z: jfloat,
) {
    runtime().bridge.lock().unwrap().update_note_expression(
        note_id as u32,
        pitch_bend_semi,
        slide_y,
        pressure_z,
    );
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_noteOffMidi(
    _env: JNIEnv,
    _class: JClass,
    note_id: jint,
) {
    runtime()
        .bridge
        .lock()
        .unwrap()
        .note_off_midi(note_id as u32);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_setPitchStrip(
    _env: JNIEnv,
    _class: JClass,
    val: jfloat,
) {
    runtime().bridge.lock().unwrap().set_pitch_strip(val);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_setModStrip(
    _env: JNIEnv,
    _class: JClass,
    val: jfloat,
) {
    runtime().bridge.lock().unwrap().set_mod_strip(val);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_panicAllNotesOff(
    _env: JNIEnv,
    _class: JClass,
) {
    runtime().bridge.lock().unwrap().panic_all_notes_off();
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_setMacro(
    _env: JNIEnv,
    _class: JClass,
    macro_idx: jint,
    normalized: jfloat,
) -> jboolean {
    if runtime()
        .bridge
        .lock()
        .unwrap()
        .set_macro(macro_idx.max(0) as usize, normalized)
    {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_setMasterReverb(
    _env: JNIEnv,
    _class: JClass,
    mix: jfloat,
    decay: jfloat,
    damping: jfloat,
) {
    runtime()
        .bridge
        .lock()
        .unwrap()
        .set_master_reverb(mix, decay, damping);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_noteTouchDown(
    _env: JNIEnv,
    _class: JClass,
    pointer_id: jint,
    x_norm: jfloat,
    y_norm: jfloat,
    touch_major_px: jfloat,
    size_norm: jfloat,
    pressure_raw: jfloat,
) {
    runtime().bridge.lock().unwrap().note_touch_down(
        pointer_id as u32,
        x_norm,
        y_norm,
        touch_major_px,
        size_norm,
        pressure_raw,
    );
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_noteTouchMove(
    _env: JNIEnv,
    _class: JClass,
    pointer_id: jint,
    x_norm: jfloat,
    y_norm: jfloat,
    touch_major_px: jfloat,
    size_norm: jfloat,
    pressure_raw: jfloat,
) {
    let _ = runtime().bridge.lock().unwrap().note_touch_move(
        pointer_id as u32,
        x_norm,
        y_norm,
        touch_major_px,
        size_norm,
        pressure_raw,
    );
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_noteTouchUp(
    _env: JNIEnv,
    _class: JClass,
    pointer_id: jint,
) {
    runtime()
        .bridge
        .lock()
        .unwrap()
        .note_touch_up(pointer_id as u32);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_setParam(
    _env: JNIEnv,
    _class: JClass,
    node_id: jint,
    param_id: jint,
    value: jfloat,
) {
    runtime()
        .bridge
        .lock()
        .unwrap()
        .set_param(node_id as u16, param_id as u8, value);
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_copyScopeSamples(
    env: JNIEnv,
    _class: JClass,
    dst: JFloatArray,
) -> jint {
    let mut buf = [0.0f32; 256];
    runtime().bridge.lock().unwrap().copy_scope_samples(&mut buf);
    let len = env.get_array_length(&dst).unwrap_or(0).clamp(0, 256) as usize;
    if len > 0 {
        let _ = env.set_float_array_region(&dst, 0, &buf[..len]);
    }
    len as jint
}

#[no_mangle]
pub extern "system" fn Java_dev_opensynth_app_OpenSynthNative_getMeterLevels(
    env: JNIEnv,
    _class: JClass,
    dst: JFloatArray,
) {
    let lvls = runtime().bridge.lock().unwrap().meter_levels();
    let _ = env.set_float_array_region(&dst, 0, &lvls);
}
