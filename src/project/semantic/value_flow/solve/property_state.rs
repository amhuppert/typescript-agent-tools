//! Property dispatch during propagation. Only runtime-key parents change
//! state. A lookup already watching an exact child still uses that child
//! when the parent widens.
use super::{Graph, Id};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PropertyState {
    Ordinary,
    /// A literal element access or an `in` test has an evaluated key
    /// without going through runtime key resolution.
    Operand(Id),
    Protocol,
    IterationRead,
    Pending,
    Resolved {
        child: usize,
    },
    Wide,
    Child {
        written: usize,
    },
}

impl PropertyState {
    pub fn written(self, property: usize) -> usize {
        match self {
            Self::Child { written } => written,
            _ => property,
        }
    }

    pub fn child(self) -> Option<usize> {
        match self {
            Self::Resolved { child } => Some(child),
            _ => None,
        }
    }
}

pub(super) struct PropertyStates(Vec<PropertyState>);

impl PropertyStates {
    pub fn new(graph: &Graph) -> Self {
        let mut states = Vec::with_capacity(graph.properties.len() + 2 * graph.iterations.len());
        states.resize(graph.properties.len(), PropertyState::Ordinary);
        // Fact collection fixes all three sources of key operands before propagation.
        // Later operations have none of their own. Exact children refer
        // back to the written operation even after it widens.
        #[allow(
            clippy::iter_over_hash_type,
            clippy::disallowed_methods,
            reason = "each key writes its own preallocated index before membership and runtime \
                      keys take precedence in that order. No graph events, queued work or ID \
                      allocation depend on hash order"
        )]
        for (&property, &slot) in graph.key_operands.iter() {
            states[property] = PropertyState::Operand(slot);
        }
        for (&property, &slot) in &graph.memberships {
            states[property] = PropertyState::Operand(slot);
        }
        for &property in graph.runtime_keys.keys() {
            states[property] = PropertyState::Pending;
        }
        Self(states)
    }

    /// Conversion hooks, copies and resolution probes append ordinary
    /// properties. Materialize their entries only when a later exact child
    /// needs space beyond them.
    pub fn get(&self, property: usize) -> PropertyState {
        self.0
            .get(property)
            .copied()
            .unwrap_or(PropertyState::Ordinary)
    }

    pub fn add(&mut self, property: usize, state: PropertyState) {
        assert!(property >= self.0.len(), "properties are append-only");
        self.0.resize(property, PropertyState::Ordinary);
        self.0.push(state);
    }

    pub fn resolve(&mut self, property: usize, child: Option<usize>) {
        debug_assert!(matches!(
            self.0[property],
            PropertyState::Pending | PropertyState::Resolved { .. }
        ));
        self.0[property] = match child {
            Some(child) => PropertyState::Resolved { child },
            None => PropertyState::Wide,
        };
    }
}

#[cfg(test)]
mod tests;
