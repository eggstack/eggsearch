//! Cutoff and model resolution rendering for the knowledge brief.

use super::*;

fn unknown_precision_resolution(
    cutoff: &ResolvedCutoff,
    canonical_model_id: Option<&str>,
    supplied_model_id: Option<&str>,
    policy: CutoffPolicy,
) -> serde_json::Value {
    let provider_official =
        cutoff.origin == crate::core::knowledge_delta::CutoffOrigin::ProviderOfficial;
    let disposition = if cutoff.origin == CutoffOrigin::Operator {
        CUTOFF_DISPOSITION_OPERATOR_DECLARED_UNKNOWN
    } else {
        CUTOFF_DISPOSITION_CALLER_DECLARED_UNKNOWN
    };
    let mut value = serde_json::json!({
        "model_id": canonical_model_id,
        "supplied_model_id": supplied_model_id,
        "status": "unknown",
        "cutoff_disposition": disposition,
        "precision": cutoff.date.precision.as_str(),
        "origin": cutoff.origin.as_str(),
        "source": cutoff.source,
        "source_url": cutoff.source_url,
        "verified_at": cutoff.verified_at,
        "reason": cutoff.reason,
        "provider_official": provider_official,
        "catalog_as_of": bundled_cutoff_snapshot().as_of(),
    });
    if let Some(object) = value
        .as_object_mut()
        .filter(|_| policy == CutoffPolicy::UpperBound)
    {
        object.insert(
            "cutoff_basis".into(),
            serde_json::json!(cutoff.basis.as_str()),
        );
        object.insert(
            "confidence".into(),
            serde_json::json!(cutoff.confidence.as_str()),
        );
    }
    value
}

pub(super) fn model_resolution(
    model_id: Option<&str>,
    cutoff: Option<&ResolvedCutoff>,
    policy: CutoffPolicy,
) -> serde_json::Value {
    let catalog_as_of = bundled_cutoff_snapshot().as_of();
    let matched = model_id.map(|model_id| Catalog::embedded().resolve(model_id));
    let canonical_model_id = matched
        .as_ref()
        .and_then(|matched| matched.entry())
        .map(|entry| entry.model_id.as_str());
    let supplied_model_id = model_id.map(|model_id| {
        let (cleaned, _) = strip_control_chars(model_id);
        cleaned.trim().to_string()
    });
    let Some(cutoff) = cutoff else {
        let conflicted = matched
            .as_ref()
            .and_then(|matched| matched.conflicted_entry());
        if policy == CutoffPolicy::PublishedOnly {
            if let Some(entry) = matched
                .as_ref()
                .and_then(|matched| matched.entry())
                .filter(|entry| entry.status != "unresolved_conflict")
            {
                return serde_json::json!({
                    "model_id": entry.model_id,
                    "supplied_model_id": supplied_model_id.as_deref(),
                    "status": "no_published_cutoff",
                    "origin": "unknown",
                    "provider_official": false,
                    "cutoff_disposition": "no_published_cutoff",
                    "policy": "published_only",
                    "catalog_as_of": catalog_as_of,
                });
            }
        }
        let mut value = serde_json::json!({
            "model_id": canonical_model_id,
            "supplied_model_id": supplied_model_id.as_deref(),
            "status": if conflicted.is_some() {
                "unresolved_conflict"
            } else {
                "unknown"
            },
            "origin": "unknown",
            "provider_official": false,
            "catalog_as_of": catalog_as_of,
        });
        if let (Some(entry), Some(object)) = (conflicted, value.as_object_mut()) {
            object.insert(
                "cutoff_disposition".into(),
                serde_json::json!("unresolved_conflict"),
            );
            object.insert("note".into(), serde_json::json!(entry.note));
            object.insert("source_url".into(), serde_json::json!(entry.source_url));
        } else if let Some(model_id) = model_id {
            let candidates = matched
                .as_ref()
                .and_then(|matched| Catalog::embedded().candidates_for(model_id, matched));
            if let Some(candidates) = candidates {
                value
                    .as_object_mut()
                    .expect("model resolution object")
                    .insert("candidates".into(), serde_json::json!(candidates));
            }
        }
        return value;
    };
    if cutoff.date.precision == DatePrecision::Unknown {
        return unknown_precision_resolution(
            cutoff,
            canonical_model_id,
            supplied_model_id.as_deref(),
            policy,
        );
    }
    let mut value = serde_json::json!({
        "model_id": canonical_model_id,
        "supplied_model_id": supplied_model_id.as_deref(),
        "status": "resolved",
        "cutoff_date": cutoff.date.normalized(),
        "precision": cutoff.date.precision.as_str(),
        "origin": cutoff.origin.as_str(),
        "source": cutoff.source,
        "source_url": cutoff.source_url,
        "verified_at": cutoff.verified_at,
        "reason": cutoff.reason,
        "provider_official": cutoff.origin == crate::core::knowledge_delta::CutoffOrigin::ProviderOfficial,
        "catalog_as_of": catalog_as_of,
    });
    if let Some(object) = value
        .as_object_mut()
        .filter(|_| policy == CutoffPolicy::UpperBound)
    {
        object.insert(
            "cutoff_basis".into(),
            serde_json::json!(cutoff.basis.as_str()),
        );
        object.insert(
            "confidence".into(),
            serde_json::json!(cutoff.confidence.as_str()),
        );
        if let Some(derivation) = cutoff.derivation.as_ref() {
            object.insert(
                "derivation".into(),
                serde_json::json!({
                    "policy": derivation.policy,
                    "policy_version": derivation.policy_version,
                    "offset_days": derivation.offset_days,
                    "confidence": derivation.confidence.as_str(),
                    "supports_after_cutoff": derivation.supports_after_cutoff,
                    "inputs": derivation.inputs,
                }),
            );
        }
    }
    value
}
