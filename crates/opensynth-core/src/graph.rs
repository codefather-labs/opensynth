//! Data-oriented Modular Patch Graph and zero-allocation topological compiler.

use crate::port::{NodeId, PortDescriptor, PortDirection, PortId};
use crate::profile::EngineProfile;

pub const MAX_NODES: usize = 64;
pub const MAX_CABLES: usize = 128;
pub const MAX_PORTS_PER_NODE: usize = 16;
pub const MAX_BLOCK_SIZE: usize = 128;

/// Patch cable connecting a source output port to a destination input port (audio or knob CV).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cable {
    pub from_node: NodeId,
    pub from_port: PortId,
    pub to_node: NodeId,
    pub to_port: PortId,
    /// Bipolar attenuverter gain (typically in [-2.0, 2.0]; 1.0 = unity, -1.0 = inverted).
    pub amount: f32,
}

impl Cable {
    pub const fn new(
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
        amount: f32,
    ) -> Self {
        Self {
            from_node,
            from_port,
            to_node,
            to_port,
            amount,
        }
    }
}

/// Static port table for a node registered in a `GraphSpec`.
#[derive(Debug, Clone, Copy)]
pub struct NodeDescriptor {
    pub id: NodeId,
    pub ports: &'static [PortDescriptor],
}

/// Errors produced when validating or compiling a patch graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphError {
    NodeCapacityExceeded,
    CableCapacityExceeded,
    ProfileNodeBudgetExceeded,
    ProfileCableBudgetExceeded,
    DuplicateNodeId(NodeId),
    UnknownNode(NodeId),
    InvalidPort(NodeId, PortId),
    InvalidPortDirection(NodeId, PortId),
    PortKindMismatch,
    CycleDetected,
}

/// Fixed-capacity graph specification (zero heap allocations, `#![no_std]` safe).
#[derive(Debug, Clone)]
pub struct GraphSpec {
    nodes: [Option<NodeDescriptor>; MAX_NODES],
    node_count: usize,
    cables: [Option<Cable>; MAX_CABLES],
    cable_count: usize,
}

impl Default for GraphSpec {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphSpec {
    pub const fn new() -> Self {
        Self {
            nodes: [None; MAX_NODES],
            node_count: 0,
            cables: [None; MAX_CABLES],
            cable_count: 0,
        }
    }

    pub fn add_node(&mut self, desc: NodeDescriptor) -> Result<(), GraphError> {
        if self.node_count >= MAX_NODES {
            return Err(GraphError::NodeCapacityExceeded);
        }
        if self.find_node_index(desc.id).is_some() {
            return Err(GraphError::DuplicateNodeId(desc.id));
        }
        self.nodes[self.node_count] = Some(desc);
        self.node_count += 1;
        Ok(())
    }

    pub fn add_cable(&mut self, cable: Cable) -> Result<(), GraphError> {
        if self.cable_count >= MAX_CABLES {
            return Err(GraphError::CableCapacityExceeded);
        }
        self.cables[self.cable_count] = Some(cable);
        self.cable_count += 1;
        Ok(())
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    pub fn cable_count(&self) -> usize {
        self.cable_count
    }

    pub fn find_node_index(&self, id: NodeId) -> Option<usize> {
        for i in 0..self.node_count {
            if let Some(n) = self.nodes[i] {
                if n.id == id {
                    return Some(i);
                }
            }
        }
        None
    }

    pub fn node_at(&self, index: usize) -> Option<NodeDescriptor> {
        if index < self.node_count {
            self.nodes[index]
        } else {
            None
        }
    }

    pub fn cable_at(&self, index: usize) -> Option<Cable> {
        if index < self.cable_count {
            self.cables[index]
        } else {
            None
        }
    }
}

/// Resolved cable using dense node indices (`0..node_count`) for O(1) audio-thread indexing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCable {
    pub from_slot: usize,
    pub from_port: usize,
    pub to_slot: usize,
    pub to_port: usize,
    pub amount: f32,
}

/// Flat, topologically-sorted execution plan ready for zero-alloc audio rendering.
#[derive(Debug, Clone)]
pub struct CompiledGraph {
    /// Execution order as dense indices into the module array (`0..node_count`).
    exec_order: [usize; MAX_NODES],
    /// Maps dense slot index -> original `NodeId`.
    slot_to_id: [NodeId; MAX_NODES],
    node_count: usize,
    /// Cables grouped by destination slot for fast accumulation before each node runs.
    cables: [ResolvedCable; MAX_CABLES],
    cable_count: usize,
}

impl CompiledGraph {
    #[inline]
    pub fn exec_order(&self) -> &[usize] {
        &self.exec_order[..self.node_count]
    }

    #[inline]
    pub fn node_id_for_slot(&self, slot: usize) -> NodeId {
        self.slot_to_id[slot]
    }

    #[inline]
    pub fn node_count(&self) -> usize {
        self.node_count
    }

    #[inline]
    pub fn cables(&self) -> &[ResolvedCable] {
        &self.cables[..self.cable_count]
    }

    #[inline]
    pub fn slot_for_node_id(&self, id: NodeId) -> Option<usize> {
        for i in 0..self.node_count {
            if self.slot_to_id[i] == id {
                return Some(i);
            }
        }
        None
    }
}

/// Compiles a `GraphSpec` into a validated, topologically sorted `CompiledGraph`.
pub struct GraphCompiler;

impl GraphCompiler {
    pub fn compile(spec: &GraphSpec, profile: &EngineProfile) -> Result<CompiledGraph, GraphError> {
        let n = spec.node_count();
        let c = spec.cable_count();

        if n > profile.max_nodes {
            return Err(GraphError::ProfileNodeBudgetExceeded);
        }
        if c > profile.max_cables {
            return Err(GraphError::ProfileCableBudgetExceeded);
        }

        let mut slot_to_id = [NodeId(0); MAX_NODES];
        for i in 0..n {
            if let Some(desc) = spec.node_at(i) {
                slot_to_id[i] = desc.id;
            }
        }

        let mut resolved = [ResolvedCable {
            from_slot: 0,
            from_port: 0,
            to_slot: 0,
            to_port: 0,
            amount: 0.0,
        }; MAX_CABLES];
        let mut in_degree = [0usize; MAX_NODES];

        // Validate every cable and compute in-degrees.
        for ci in 0..c {
            let cable = spec.cable_at(ci).unwrap();
            let from_slot = spec
                .find_node_index(cable.from_node)
                .ok_or(GraphError::UnknownNode(cable.from_node))?;
            let to_slot = spec
                .find_node_index(cable.to_node)
                .ok_or(GraphError::UnknownNode(cable.to_node))?;

            let from_desc = spec.node_at(from_slot).unwrap();
            let to_desc = spec.node_at(to_slot).unwrap();

            let from_port = find_port(from_desc.ports, cable.from_port)
                .ok_or(GraphError::InvalidPort(cable.from_node, cable.from_port))?;
            let to_port = find_port(to_desc.ports, cable.to_port)
                .ok_or(GraphError::InvalidPort(cable.to_node, cable.to_port))?;

            if from_port.direction != PortDirection::Output {
                return Err(GraphError::InvalidPortDirection(
                    cable.from_node,
                    cable.from_port,
                ));
            }
            if to_port.direction != PortDirection::Input {
                return Err(GraphError::InvalidPortDirection(
                    cable.to_node,
                    cable.to_port,
                ));
            }
            if !from_port.kind.can_connect_to(to_port.kind) {
                return Err(GraphError::PortKindMismatch);
            }
            if (cable.from_port.0 as usize) >= MAX_PORTS_PER_NODE {
                return Err(GraphError::InvalidPort(cable.from_node, cable.from_port));
            }
            if (cable.to_port.0 as usize) >= MAX_PORTS_PER_NODE {
                return Err(GraphError::InvalidPort(cable.to_node, cable.to_port));
            }

            resolved[ci] = ResolvedCable {
                from_slot,
                from_port: cable.from_port.0 as usize,
                to_slot,
                to_port: cable.to_port.0 as usize,
                amount: cable.amount,
            };
            in_degree[to_slot] += 1;
        }

        // Iterative Kahn's topological sort (deterministic, zero heap allocations).
        let mut queue = [0usize; MAX_NODES];
        let mut q_head = 0usize;
        let mut q_tail = 0usize;

        for i in 0..n {
            if in_degree[i] == 0 {
                queue[q_tail] = i;
                q_tail += 1;
            }
        }

        let mut exec_order = [0usize; MAX_NODES];
        let mut out_len = 0usize;

        while q_head < q_tail {
            let u = queue[q_head];
            q_head += 1;
            exec_order[out_len] = u;
            out_len += 1;

            for ci in 0..c {
                if resolved[ci].from_slot == u {
                    let v = resolved[ci].to_slot;
                    in_degree[v] -= 1;
                    if in_degree[v] == 0 {
                        queue[q_tail] = v;
                        q_tail += 1;
                    }
                }
            }
        }

        if out_len != n {
            return Err(GraphError::CycleDetected);
        }

        Ok(CompiledGraph {
            exec_order,
            slot_to_id,
            node_count: n,
            cables: resolved,
            cable_count: c,
        })
    }
}

fn find_port(ports: &'static [PortDescriptor], id: PortId) -> Option<PortDescriptor> {
    let mut i = 0;
    while i < ports.len() {
        if ports[i].id == id {
            return Some(ports[i]);
        }
        i += 1;
    }
    None
}
