//! Uniform `DspModule` trait and zero-allocation `GraphRunner`.

use crate::expression::VoiceExpression;
use crate::graph::{CompiledGraph, MAX_BLOCK_SIZE, MAX_NODES, MAX_PORTS_PER_NODE};
use crate::port::{ParamId, PortId};

/// Per-block processing context passed to every module.
#[derive(Debug, Clone, Copy)]
pub struct ProcessContext {
    pub sample_rate: f32,
    pub block_size: usize,
    pub oversampling: u8,
    pub expression: VoiceExpression,
}

/// Fixed-size block buffers for a module's ports (`0..MAX_PORTS_PER_NODE`).
#[derive(Debug, Clone)]
pub struct PortBuffers {
    data: [[f32; MAX_BLOCK_SIZE]; MAX_PORTS_PER_NODE],
}

impl Default for PortBuffers {
    fn default() -> Self {
        Self::new()
    }
}

impl PortBuffers {
    pub const fn new() -> Self {
        Self {
            data: [[0.0; MAX_BLOCK_SIZE]; MAX_PORTS_PER_NODE],
        }
    }

    #[inline]
    pub fn clear_block(&mut self, block_size: usize) {
        let len = block_size.min(MAX_BLOCK_SIZE);
        for port in &mut self.data {
            for s in &mut port[..len] {
                *s = 0.0;
            }
        }
    }

    #[inline]
    pub fn port(&self, id: PortId) -> &[f32] {
        &self.data[id.0 as usize]
    }

    #[inline]
    pub fn port_mut(&mut self, id: PortId) -> &mut [f32] {
        &mut self.data[id.0 as usize]
    }

    #[inline]
    pub fn port_raw(&self, idx: usize) -> &[f32] {
        &self.data[idx]
    }

    #[inline]
    pub fn port_raw_mut(&mut self, idx: usize) -> &mut [f32] {
        &mut self.data[idx]
    }
}

/// Trait implemented by every modular synth component (oscillators, filters, envs, LFOs, FX, mocks).
pub trait DspModule {
    fn set_param(&mut self, param: ParamId, value: f32);
    fn reset(&mut self);
    fn process(&mut self, ctx: &ProcessContext, inputs: &PortBuffers, outputs: &mut PortBuffers);
}

/// Zero-allocation audio-thread graph executor.
/// Holds per-slot output buffers and a shared scratch input buffer so `render_block`
/// performs zero heap allocations.
pub struct GraphRunner {
    node_outputs: [PortBuffers; MAX_NODES],
    scratch_inputs: PortBuffers,
}

impl Default for GraphRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphRunner {
    pub const fn new() -> Self {
        Self {
            node_outputs: [const { PortBuffers::new() }; MAX_NODES],
            scratch_inputs: PortBuffers::new(),
        }
    }

    /// Execute one audio block across all modules in topological order.
    /// Sums all incoming cables (scaled by `cable.amount`) into each destination port/knob CV input.
    pub fn render_block<M: DspModule>(
        &mut self,
        compiled: &CompiledGraph,
        modules: &mut [M],
        ctx: &ProcessContext,
    ) {
        let len = ctx.block_size.min(MAX_BLOCK_SIZE);
        let cables = compiled.cables();

        for &slot in compiled.exec_order() {
            self.scratch_inputs.clear_block(len);

            // Accumulate all cables feeding this node's audio & knob CV inputs.
            for cable in cables {
                if cable.to_slot == slot {
                    let src = self.node_outputs[cable.from_slot].port_raw(cable.from_port);
                    let dst = self.scratch_inputs.port_raw_mut(cable.to_port);
                    let amt = cable.amount;
                    for i in 0..len {
                        dst[i] += src[i] * amt;
                    }
                }
            }

            let out = &mut self.node_outputs[slot];
            out.clear_block(len);
            modules[slot].process(ctx, &self.scratch_inputs, out);
        }
    }

    /// Inspect output buffer for a given dense slot index after `render_block`.
    #[inline]
    pub fn slot_output(&self, slot: usize, port: PortId) -> &[f32] {
        self.node_outputs[slot].port(port)
    }
}
