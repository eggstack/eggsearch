const OPTIONAL_KEYS: &[&str] = &[
    "excerpt_economy",
    "suggested_fetches",
    "next_actions",
    "providers_queried",
    "routing_summary",
    "workflow_coverage",
    "capability_enforcement",
    "suggested_fetches_omitted",
    "next_actions_omitted",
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
