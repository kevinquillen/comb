use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// Validate feature bookkeeping and render a deterministic coverage table.
///
/// Upstream metadata must match the inventory; only status, reason,
/// implementation path, and test IDs may differ. Passing entries require
/// implementation and test references, but this function does not execute those
/// tests or verify that referenced paths exist. Counts describe declared status.
///
/// # Errors
///
/// Rejects missing metadata, duplicate or unknown features, inventory drift,
/// unsupported statuses, and passing claims without implementation or test IDs.
pub fn coverage(manifest: &Value) -> Result<String, String> {
    let features = manifest["features"]
        .as_array()
        .ok_or("missing feature list")?;
    let inventory = manifest["inventory"]["features"]
        .as_array()
        .ok_or("missing inventory")?;
    if features.len() != inventory.len() {
        return Err("manifest feature count differs from the inventory".into());
    }
    let statuses = ["unstarted", "partial", "passing", "blocked"];
    let mut ids = BTreeSet::new();
    let mut counts = BTreeMap::<&str, [usize; 4]>::new();
    for feature in features {
        let id = feature["id"].as_str().ok_or("missing feature ID")?;
        if !ids.insert(id) {
            return Err(format!("duplicate feature ID: {id}"));
        }
        let source = inventory
            .iter()
            .find(|entry| entry["id"] == id)
            .ok_or_else(|| format!("unknown feature: {id}"))?;
        let mut upstream_fields = feature.clone();
        for key in ["status", "reason", "implementation_path", "test_ids"] {
            upstream_fields
                .as_object_mut()
                .ok_or("feature must be an object")?
                .remove(key);
        }
        if &upstream_fields != source {
            return Err(format!("upstream metadata changed for {id}"));
        }
        let status = feature["status"]
            .as_str()
            .ok_or_else(|| format!("missing status for {id}"))?;
        let index = statuses
            .iter()
            .position(|value| *value == status)
            .ok_or_else(|| format!("unknown status for {id}: {status}"))?;
        if status == "passing"
            && (feature["implementation_path"]
                .as_str()
                .is_none_or(str::is_empty)
                || feature["test_ids"].as_array().is_none_or(Vec::is_empty))
        {
            return Err(format!(
                "passing feature lacks implementation or differential test IDs: {id}"
            ));
        }
        let kind = feature["kind"].as_str().ok_or("missing feature kind")?;
        counts.entry(kind).or_default()[index] += 1;
    }
    let mut summary = format!(
        "# Compatibility coverage\n\nUpstream: {} at {}.\n\n{} inventoried features. Status comes from compatibility/manifest.json.\nCounts include abstract declarations and interfaces where present.\n\n| Kind | Unstarted | Partial | Passing | Blocked |\n| --- | ---: | ---: | ---: | ---: |\n",
        manifest["upstream"]["tag"]
            .as_str()
            .ok_or("missing upstream tag")?,
        manifest["upstream"]["commit"]
            .as_str()
            .ok_or("missing upstream commit")?,
        features.len()
    );
    for (kind, values) in counts {
        summary.push_str(&format!(
            "| {kind} | {} | {} | {} | {} |\n",
            values[0], values[1], values[2], values[3]
        ));
    }
    summary.push_str("\nThis is an inventory, not a parity claim. Diagnostic suffixes, dynamic messages,\nresolved dependencies, and per-API fixture mapping still require review.\n");
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::coverage;

    /// Provide a consistent inventory/status pair for testing invalid claims.
    fn manifest() -> serde_json::Value {
        json!({
            "upstream": {"tag": "4.0.4", "commit": "example"},
            "inventory": {"features": [{"id": "sniff:Example.Rule", "kind": "sniff"}]},
            "features": [{"id": "sniff:Example.Rule", "kind": "sniff", "status": "unstarted",
                "reason": "not ported", "implementation_path": null, "test_ids": []}]
        })
    }

    #[test]
    fn incomplete_and_invented_claims_are_rejected() {
        let mut value = manifest();
        value["features"][0]["status"] = json!("passing");
        assert!(coverage(&value).is_err());
        value["features"][0]["status"] = json!("skipped");
        assert!(coverage(&value).is_err());
        value["features"] = json!([]);
        assert!(coverage(&value).is_err());
    }

    #[test]
    fn upstream_metadata_is_immutable_and_status_is_counted() {
        let mut value = manifest();
        assert!(
            coverage(&value)
                .unwrap()
                .contains("| sniff | 1 | 0 | 0 | 0 |")
        );
        value["features"][0]["kind"] = json!("unsupported");
        assert!(coverage(&value).is_err());
    }
}
