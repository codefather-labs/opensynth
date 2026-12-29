//! Android-only JNI & Google Oboe low-latency audio stream bindings.

use std::sync::{Arc, Mutex, OnceLock};

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jfloat, jint};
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
        .set_sharing_mode(SharingMode::Exclusive)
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
