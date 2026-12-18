const OPTIONAL_KEYS: &[&str] = &[
    "excerpt_economy",
    "suggested_fetches",
    "next_actions",
    "providers_queried",
    "workflow_coverage",
    "capability_enforcement",
    "query",
];

pub(super) fn prune_optional_key(value: &mut serde_json::Value) -> bool {
    let Some(object) = value.as_object_mut() else {
        return false;
    };
    for key in OPTIONAL_KEYS {
        if object.remove(*key).is_some() {
            return true;
        }
    }
    false
}

pub(super) const fn optional_keys() -> &'static [&'static str] {
    OPTIONAL_KEYS
}

#[cfg(test)]
const PROTECTED_BRIEF_KEYS: &[&str] = &[
    "applicability",
    "capability_summary",
    "claims",
    "derived_intent",
    "entries",
    "evidence_gaps",
    "links",
    "next_actions_omitted",
    "projection_entries_truncated",
    "projection_excerpts_trimmed",
    "providers_failed",
    "resolved_hints_summary",
    "resolved_identifiers",
    "retrieval_status",
    "routing_summary",
    "security_context",
    "site_map",
    "structured_warnings",
    "suggested_fetches_omitted",
    "trust_markers",
    "vulnerabilities",
    "warnings",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_keys_are_disjoint_from_protected_truth_and_evidence_keys() {
        for optional in optional_keys() {
            assert!(
                !PROTECTED_BRIEF_KEYS.contains(optional),
                "optional key {optional} is protected"
            );
        }
    }
}
