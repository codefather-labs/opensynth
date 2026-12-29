//! Mocked integration tests for `opensynth-core` (Task 1 — journal#7).
//! Verifies:
//! 1. 3-stage modular pipeline with arbitrary knob CV modulation (ConstantCv -> GainMod knob -> AudioProbe).
//! 2. Multi-cable bipolar summing into a single knob CV input.
//! 3. Zero heap allocations during `GraphRunner::render_block` via a counting global allocator.
//! 4. Env-gated planned callbacks (`t1_graph_compile`, `t1_zero_alloc_render`) when `MULTITOOL_DEBUG_MODE=1`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::net::TcpStream;
use std::sync::atomic::{AtomicUsize, Ordering};

use opensynth_core::{
    Cable, DspModule, EngineProfile, GraphCompiler, GraphError, GraphRunner, GraphSpec,
    NodeDescriptor, NodeId, ParamId, PortBuffers, PortDescriptor, PortDirection, PortId, PortKind,
    ProcessContext, VoiceExpression,
};

struct CountingAllocator;

static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

// --- Mock DSP modules ---

static CONST_CV_PORTS: &[PortDescriptor] = &[PortDescriptor {
    id: PortId(0),
    name: "cv_out",
    kind: PortKind::Cv,
    direction: PortDirection::Output,
}];

static CONST_AUDIO_PORTS: &[PortDescriptor] = &[PortDescriptor {
    id: PortId(0),
    name: "audio_out",
    kind: PortKind::Audio,
    direction: PortDirection::Output,
}];

static GAIN_MOD_PORTS: &[PortDescriptor] = &[
    PortDescriptor {
        id: PortId(0),
        name: "audio_in",
        kind: PortKind::Audio,
        direction: PortDirection::Input,
    },
    PortDescriptor {
        id: PortId(1),
        name: "gain_cv_in",
        kind: PortKind::Cv,
        direction: PortDirection::Input,
    },
    PortDescriptor {
        id: PortId(2),
        name: "audio_out",
        kind: PortKind::Audio,
        direction: PortDirection::Output,
    },
];

static PROBE_PORTS: &[PortDescriptor] = &[
    PortDescriptor {
        id: PortId(0),
        name: "audio_in",
        kind: PortKind::Audio,
        direction: PortDirection::Input,
    },
    PortDescriptor {
        id: PortId(1),
        name: "audio_out",
        kind: PortKind::Audio,
        direction: PortDirection::Output,
    },
];

enum MockModule {
    ConstantCv { value: f32 },
    ConstantAudio { value: f32 },
    GainMod { base_gain: f32 },
    AudioProbe { last_peak: f32 },
}

impl DspModule for MockModule {
    fn set_param(&mut self, _param: ParamId, value: f32) {
        match self {
            MockModule::ConstantCv { value: v } => *v = value,
            MockModule::ConstantAudio { value: v } => *v = value,
            MockModule::GainMod { base_gain } => *base_gain = value,
            MockModule::AudioProbe { .. } => {}
        }
    }

    fn reset(&mut self) {
        if let MockModule::AudioProbe { last_peak } = self {
            *last_peak = 0.0;
        }
    }

    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers) {
        let len = ctx.block_size;
        match self {
            MockModule::ConstantCv { value } => {
                for s in &mut outputs.port_mut(PortId(0))[..len] {
                    *s = *value;
                }
            }
            MockModule::ConstantAudio { value } => {
                for s in &mut outputs.port_mut(PortId(0))[..len] {
                    *s = *value;
                }
            }
            MockModule::GainMod { base_gain } => {
                let ain = inputs.port(PortId(0));
                let gcv = inputs.port(PortId(1));
                let aout = outputs.port_mut(PortId(2));
                for i in 0..len {
                    aout[i] = ain[i] * (*base_gain + gcv[i]);
                }
            }
            MockModule::AudioProbe { last_peak } => {
                let ain = inputs.port(PortId(0));
                let aout = outputs.port_mut(PortId(1));
                let mut peak = 0.0f32;
                for i in 0..len {
                    aout[i] = ain[i];
                    let a = ain[i].abs();
                    if a > peak {
                        peak = a;
                    }
                }
                *last_peak = peak;
            }
        }
    }
}

fn emit_debug_callback(label: &str, text: &str) {
    if std::env::var("MULTITOOL_DEBUG_MODE").ok().as_deref() != Some("1") {
        return;
    }
    let Ok(url) = std::env::var("MULTITOOL_CALLBACK_URL") else {
        return;
    };
    let Some(rest) = url.strip_prefix("http://") else {
        return;
    };
    let Some((host_port, path_part)) = rest.split_once('/') else {
        return;
    };
    let path = format!("/{}", path_part);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let uuid = format!("{}-{}", label, nanos);
    let escaped_text = text.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!(
        "{{\"uuid\":\"{}\",\"type\":\"notification\",\"label\":\"{}\",\"text\":\"{}\"}}",
        uuid, label, escaped_text
    );
    let req = format!(
        "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        path,
        host_port,
        body.len(),
        body
    );
    if let Ok(mut stream) = TcpStream::connect(host_port) {
        let _ = stream.write_all(req.as_bytes());
    }
}

#[test]
fn unit_topo_sort_and_cycle_rejection() {
    let profile = EngineProfile::hardware_mcu(48_000.0);

    // Reverse registration order: Probe(3) -> GainMod(2) -> ConstAudio(1)
    let mut spec = GraphSpec::new();
    spec.add_node(NodeDescriptor {
        id: NodeId(3),
        ports: PROBE_PORTS,
    })
    .unwrap();
    spec.add_node(NodeDescriptor {
        id: NodeId(2),
        ports: GAIN_MOD_PORTS,
    })
    .unwrap();
    spec.add_node(NodeDescriptor {
        id: NodeId(1),
        ports: CONST_AUDIO_PORTS,
    })
    .unwrap();
    spec.add_cable(Cable::new(NodeId(1), PortId(0), NodeId(2), PortId(0), 1.0))
        .unwrap();
    spec.add_cable(Cable::new(NodeId(2), PortId(2), NodeId(3), PortId(0), 1.0))
        .unwrap();

    let compiled = GraphCompiler::compile(&spec, &profile).expect("valid DAG should compile");
    let order_ids: Vec<NodeId> = compiled
        .exec_order()
        .iter()
        .map(|&slot| compiled.node_id_for_slot(slot))
        .collect();
    assert_eq!(order_ids, vec![NodeId(1), NodeId(2), NodeId(3)]);

    // Now introduce a cycle: Probe(3) audio_out -> GainMod(2) audio_in
    spec.add_cable(Cable::new(NodeId(3), PortId(1), NodeId(2), PortId(0), 0.5))
        .unwrap();
    assert_eq!(
        GraphCompiler::compile(&spec, &profile).unwrap_err(),
        GraphError::CycleDetected
    );
}

#[test]
fn unit_profile_budget_enforced() {
    let mcu = EngineProfile::hardware_mcu(48_000.0);
    let mut spec = GraphSpec::new();
    for i in 0..=mcu.max_nodes {
        spec.add_node(NodeDescriptor {
            id: NodeId(i as u16),
            ports: CONST_CV_PORTS,
        })
        .unwrap();
    }
    assert_eq!(
        GraphCompiler::compile(&spec, &mcu).unwrap_err(),
        GraphError::ProfileNodeBudgetExceeded
    );

    // Same graph succeeds on AndroidMobile / DesktopUnleashed
    let android = EngineProfile::android_mobile(48_000.0);
    assert!(GraphCompiler::compile(&spec, &android).is_ok());
}

#[test]
fn integration_three_stage_knob_cv_and_zero_alloc_render() {
    let profile = EngineProfile::desktop_unleashed(48_000.0);
    let mut spec = GraphSpec::new();

    // Slot 0: Audio source = 0.5
    spec.add_node(NodeDescriptor {
        id: NodeId(10),
        ports: CONST_AUDIO_PORTS,
    })
    .unwrap();
    // Slot 1: Modulator A = +0.6 (patched with amount +0.5 -> +0.30)
    spec.add_node(NodeDescriptor {
        id: NodeId(11),
        ports: CONST_CV_PORTS,
    })
    .unwrap();
    // Slot 2: Modulator B = +0.4 (patched with amount -0.25 -> -0.10)
    spec.add_node(NodeDescriptor {
        id: NodeId(12),
        ports: CONST_CV_PORTS,
    })
    .unwrap();
    // Slot 3: GainMod (base_gain = 0.5, effective gain = 0.5 + 0.30 - 0.10 = 0.70, out = 0.5 * 0.70 = 0.35)
    spec.add_node(NodeDescriptor {
        id: NodeId(13),
        ports: GAIN_MOD_PORTS,
    })
    .unwrap();
    // Slot 4: AudioProbe
    spec.add_node(NodeDescriptor {
        id: NodeId(14),
        ports: PROBE_PORTS,
    })
    .unwrap();

    spec.add_cable(Cable::new(NodeId(10), PortId(0), NodeId(13), PortId(0), 1.0))
        .unwrap();
    spec.add_cable(Cable::new(NodeId(11), PortId(0), NodeId(13), PortId(1), 0.5))
        .unwrap();
    spec.add_cable(Cable::new(
        NodeId(12),
        PortId(0),
        NodeId(13),
        PortId(1),
        -0.25,
    ))
    .unwrap();
    spec.add_cable(Cable::new(NodeId(13), PortId(2), NodeId(14), PortId(0), 1.0))
        .unwrap();

    let compiled = GraphCompiler::compile(&spec, &profile).expect("compile 3-stage pipeline");
    emit_debug_callback(
        "t1_graph_compile",
        &format!(
            "nodes={}, cables={}, topo_order={:?}",
            compiled.node_count(),
            compiled.cables().len(),
            compiled.exec_order()
        ),
    );

    let mut modules = [
        MockModule::ConstantAudio { value: 0.5 },
        MockModule::ConstantCv { value: 0.6 },
        MockModule::ConstantCv { value: 0.4 },
        MockModule::GainMod { base_gain: 0.5 },
        MockModule::AudioProbe { last_peak: 0.0 },
    ];

    // Allocate runner on heap once before audio block (simulating init-time setup).
    let mut runner = Box::new(GraphRunner::new());
    let ctx = ProcessContext {
        sample_rate: profile.sample_rate,
        block_size: 64,
        oversampling: profile.oversampling,
        expression: VoiceExpression::default(),
    };

    // Measure allocations strictly across `render_block`.
    let before = ALLOC_COUNT.load(Ordering::SeqCst);
    runner.render_block(&compiled, &mut modules, &ctx);
    let after = ALLOC_COUNT.load(Ordering::SeqCst);
    let allocs_during_render = after - before;

    assert_eq!(
        allocs_during_render, 0,
        "render_block must perform zero heap allocations"
    );

    let probe_slot = compiled.slot_for_node_id(NodeId(14)).unwrap();
    let out = runner.slot_output(probe_slot, PortId(1));
    for &sample in &out[..64] {
        assert!((sample - 0.35).abs() < 1e-6, "expected 0.35, got {}", sample);
    }

    let peak = match modules[4] {
        MockModule::AudioProbe { last_peak } => last_peak,
        _ => unreachable!(),
    };
    assert!((peak - 0.35).abs() < 1e-6);

    emit_debug_callback(
        "t1_zero_alloc_render",
        &format!("peak={:.4}, allocs={}", peak, allocs_during_render),
    );
}
