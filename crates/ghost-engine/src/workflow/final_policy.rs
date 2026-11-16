use super::{FinalCorrectionLimits, Node};
use crate::slice::repair::RepairPolicy;
use ghost_core::error::{Error, Result};
use serde::{
    de::{value::MapAccessDeserializer, MapAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    marker::PhantomData,
};

/// Admission policy only; does not dispatch workers, account calls or authorize repairs.
#[derive(Debug, Clone, Serialize)]
pub struct FinalCorrectionPolicy {
    pub node_id: String,
    pub limits: FinalCorrectionLimits,
}

impl<'de> Deserialize<'de> for FinalCorrectionPolicy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            node_id: String,
            #[serde(deserialize_with = "deserialize_object")]
            limits: FinalCorrectionLimits,
        }

        let wire: Wire = deserialize_object(deserializer)?;
        Ok(Self {
            node_id: wire.node_id,
            limits: wire.limits,
        })
    }
}

// Derived struct deserializers also accept positional sequences. Keep the original
// map stream (including duplicate keys) while requiring objects at both boundaries.
fn deserialize_object<'de, D, T>(deserializer: D) -> std::result::Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Object<T>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
        type Value = T;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object")
        }

        fn visit_map<M: MapAccess<'de>>(self, map: M) -> std::result::Result<T, M::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_map(Object(PhantomData))
}

impl FinalCorrectionPolicy {
    /// Call only after Plan's DAG and ownership-path validators have succeeded.
    /// This checks the designated sink's ancestry, not a second scheduling order.
    pub(super) fn validate_for(&self, nodes: &[Node], repair: Option<&RepairPolicy>) -> Result<()> {
        self.limits.validate()?;
        if self.limits.max_repairs != 1 || self.limits.max_worker_calls != 4 {
            return Err(Error::Validation(
                "final correction requires max_repairs 1 and max_worker_calls 4".into(),
            ));
        }
        if self.node_id.trim().is_empty() {
            return Err(Error::Validation("final correction requires a node_id".into()));
        }
        if !(1..=3).contains(&nodes.len()) {
            return Err(Error::Validation("final correction requires 1..=3 initial nodes".into()));
        }
        if !matches!(repair, Some(policy) if policy.max_repairs == 0) {
            return Err(Error::Validation(
                "final correction requires explicit global repair.max_repairs 0".into(),
            ));
        }

        let mut by_id = BTreeMap::new();
        for node in nodes {
            if by_id.insert(node.id.as_str(), node).is_some() {
                return Err(Error::Validation(format!("duplicate node id {}", node.id)));
            }
        }
        for node in nodes {
            for dependency in &node.depends_on {
                if !by_id.contains_key(dependency.as_str()) {
                    return Err(Error::Validation(format!("missing dependency {dependency}")));
                }
            }
        }
        let final_node = by_id.get(self.node_id.as_str()).ok_or_else(|| {
            Error::Validation(format!("final correction node {} does not exist", self.node_id))
        })?;
        if nodes.iter().any(|node| node.depends_on.contains(&self.node_id)) {
            return Err(Error::Validation("final correction node must be terminal".into()));
        }

        let mut ancestors = BTreeSet::new();
        let mut pending = vec![*final_node];
        while let Some(node) = pending.pop() {
            if !ancestors.insert(node.id.as_str()) {
                continue;
            }
            for dependency in &node.depends_on {
                let predecessor = by_id.get(dependency.as_str()).ok_or_else(|| {
                    Error::Validation(format!("missing dependency {dependency}"))
                })?;
                pending.push(*predecessor);
            }
        }
        // No dependents plus every other node in its ancestry implies a unique sink.
        if ancestors.len() != nodes.len() {
            return Err(Error::Validation(
                "every other node must transitively precede the final correction node".into(),
            ));
        }
        for node in nodes.iter().filter(|node| node.id != self.node_id) {
            for owned in &node.owns {
                if !final_node.owns.iter().any(|scope| {
                    scope == owned || (scope.ends_with('/') && owned.starts_with(scope))
                }) {
                    return Err(Error::Validation(format!(
                        "final correction node does not cover ownership {owned} from {}", node.id
                    )));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "final_policy_tests.rs"]
mod tests;
