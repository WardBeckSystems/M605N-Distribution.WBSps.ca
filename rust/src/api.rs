// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The API (Application Programming Interface) of DISTRIBUTION: GET and POST /api/dist, the devices list (GET /api/plugins), and the test of the install
//! profile (`would_start`).
//!
//! Why a separate file: the API reads and changes the DAs, but the sync to Discovery and the disk are other jobs.
//! Used by: lib.rs (re-exports `status`, `devices`, `control`, `would_start`), plugin.rs.

use crate::store::save;
use crate::{clean_name, default_name, label, sources, state, sync, valid_id, wrap_id, DistributionAmplifier, OUTPUTS, OWNER, RACK};
use serde_json::{json, Map, Value};
use wbs_common::dry_run;
use wbs_plugin::services;
use wbs_sdp as sdp;

/// Tells if this POST /api/dist body puts something on the wire (an output switched on, or a source given to a DA).
/// A switch off, a name, and the SAP (Session Announcement Protocol) / RAVENNA (RAVENNA audio-over-IP technology) / NMOS
/// (Networked Media Open Specifications) keys do not.
///
/// Why: a Tap that must not transmit refuses only the bodies that start something.
pub fn would_start(body: &Map<String, Value>) -> bool {
    body.get("on").and_then(Value::as_bool) == Some(true) || body.get("from").and_then(Value::as_str).is_some_and(|source_key| !source_key.trim().is_empty())
}

/// Gives the state of output `k` of DA `id`: its name, its switch, and what Discovery has on the wire for it.
fn out_json(on_wire: &Value, id: &str, da: &DistributionAmplifier, output: usize) -> Value {
    let wired = &on_wire[wrap_id(id, output)];
    let has = wired.is_object();
    json!({
        "out": output + 1,
        "name": if has { wired["name"].clone() } else { Value::from(if da.names[output].is_empty() { default_name(&da.from_name, output) } else { da.names[output].clone() }) },
        "named": !da.names[output].is_empty(),
        "on": da.on[output],
        "on_sap": has && wired["on_sap"].as_bool().unwrap_or(false),
        "on_ravenna": has && wired["on_ravenna"].as_bool().unwrap_or(false),
        "on_nmos": has && wired["on_nmos"].as_bool().unwrap_or(false),
        "double": if has { wired["double"].clone() } else { Value::Null },
        "error": if has { wired["error"].clone() } else { Value::Null },
        "sdp": if has { wired["sdp"].clone() } else { Value::Null },
    })
}

/// Gives the state for GET /api/dist: each DA (the ten of the rack, then the others), the sources, and why the
/// outputs are refused.
///
/// Why: the DISTRIBUTION face draws from this answer.
pub fn status() -> Value {
    let heard_sources = sources();
    let on_wire = services::discovery().owned(OWNER);
    let kept = state();
    let mut amplifiers = Map::new();
    let fresh = DistributionAmplifier::default();
    let mut ids: Vec<String> = RACK.iter().map(|rack_id| rack_id.to_string()).collect();
    ids.extend(kept.keys().filter(|kept_id| !RACK.contains(&kept_id.as_str())).cloned());
    for id in ids {
        let amplifier = kept.get(&id).unwrap_or(&fresh);
        let source = heard_sources.iter().find(|candidate| !amplifier.from.is_empty() && candidate.key == amplifier.from);
        let facts = source.map(|stream| sdp::facts(&stream.sdp)).unwrap_or_default();
        amplifiers.insert(
            id.clone(),
            json!({
                "id": id, "from": amplifier.from, "from_name": amplifier.from_name, "heard": source.is_some(),
                "protocol": source.map(|stream| stream.protocol.clone()),
                "multicast_ip": facts.group, "port": facts.port, "encoding": facts.encoding, "sample_rate": facts.sample_rate, "channels": facts.channels,
                "sap": amplifier.sap, "ravenna": amplifier.ravenna, "nmos": amplifier.nmos, "error": amplifier.error,
                "outs": (0..OUTPUTS).map(|output| out_json(&on_wire, &id, amplifier, output)).collect::<Vec<_>>(),
            }),
        );
    }
    json!({
        "das": amplifiers,
        "outs": OUTPUTS,
        "sources": heard_sources.iter().map(|source| {
            let facts = sdp::facts(&source.sdp);
            json!({"key": source.key, "name": source.name, "protocol": source.protocol, "multicast_ip": facts.group, "port": facts.port, "channels": facts.channels, "sample_rate": facts.sample_rate})
        }).collect::<Vec<_>>(),
        "dry_run": dry_run(),
        // The install profile: why no output can be on the wire now (the XTM (Ward-Beck XTM console) shows the yellow dot alarm), or null.
        "refused": wbs_common::profile::refuse_test_signal(),
    })
}

/// Gives the DAs as devices of the plugin (GET /api/plugins): the ten of the rack, then the others kept. It reads only
/// the kept state (no source lookup, no Discovery call): the source of each DA, and its eight outputs.
///
/// Why: the Tap lists each device of each plugin, and the call must be fast.
pub fn devices() -> Vec<wbs_plugin::Device> {
    let kept = state();
    let fresh = DistributionAmplifier::default();
    let mut ids: Vec<String> = RACK.iter().map(|rack_id| rack_id.to_string()).collect();
    ids.extend(kept.keys().filter(|kept_id| !RACK.contains(&kept_id.as_str())).cloned());
    ids.into_iter()
        .map(|id| {
            let amplifier = kept.get(&id).unwrap_or(&fresh);
            let outputs: Vec<Value> = (0..OUTPUTS)
                .map(|output| {
                    let name = if amplifier.names[output].is_empty() { default_name(&amplifier.from_name, output) } else { amplifier.names[output].clone() };
                    json!({"out": output + 1, "id": wrap_id(&id, output), "name": name, "on": amplifier.on[output]})
                })
                .collect();
            wbs_plugin::Device {
                label: label(&id),
                kind: "distribution-amp".into(),
                on: !amplifier.from.is_empty() && amplifier.error.is_none(),
                reads: if amplifier.from.is_empty() { Vec::new() } else { vec![amplifier.from.clone()] },
                endpoints: vec![format!("/api/dist#{id}")],
                // `input_places`: one input place, listed also while nothing is connected (XTM (Ward-Beck XTM console) issue 260)
                extra: json!({
                    "input_places": 1, "from_name": amplifier.from_name, "sap": amplifier.sap, "ravenna": amplifier.ravenna, "nmos": amplifier.nmos,
                    "error": amplifier.error, "outs": outputs,
                }),
                id,
                ..Default::default()
            }
        })
        .collect()
}

/// Does one POST /api/dist: the source and keys of a DA, or the name and switch of one output. Saves dist.json, syncs
/// Discovery and answers with the state of the DA.
///
/// Why: each pick, key and name of the DISTRIBUTION face comes here.
pub fn control(body: &Map<String, Value>) -> Result<Value, String> {
    let id = body.get("id").and_then(Value::as_str).ok_or("id is missing")?.to_string();
    if !valid_id(&id) {
        return Err(format!("no DA '{id}' (DA, DA.2 … DA.99)"));
    }
    let boolean_of = |key: &str| body.get(key).and_then(Value::as_bool);
    let heard_sources = sources();
    {
        let mut kept = state();
        let mut amplifier = kept.get(&id).cloned().unwrap_or_default();
        if let Some(from) = body.get("from") {
            let from = from.as_str().unwrap_or_default().trim().to_string();
            if !from.is_empty() {
                amplifier.from_name = heard_sources.iter().find(|source| source.key == from).ok_or_else(|| format!("no stream {from}"))?.name.clone();
            } else {
                amplifier.from_name.clear();
            }
            amplifier.from = from;
        }
        for (key, field) in [("sap", &mut amplifier.sap), ("ravenna", &mut amplifier.ravenna), ("nmos", &mut amplifier.nmos)] {
            if let Some(value) = boolean_of(key) {
                *field = value;
            }
        }
        if let Some(output_field) = body.get("out") {
            let output = output_field.as_u64().filter(|candidate| (1..=OUTPUTS as u64).contains(candidate)).ok_or(format!("out must be 1 … {OUTPUTS}"))? as usize - 1;
            if let Some(name) = body.get("name") {
                amplifier.names[output] = name.as_str().and_then(clean_name).unwrap_or_default();
            }
            if let Some(on) = boolean_of("on") {
                amplifier.on[output] = on;
            }
        }
        kept.insert(id.clone(), amplifier);
        save(&kept);
    }
    sync();
    Ok(status()["das"][&id].clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_are_told_from_stops() {
        let map_of = |text: &str| serde_json::from_str::<Map<String, Value>>(text).unwrap();
        assert!(would_start(&map_of(r#"{"id": "DA", "out": 1, "on": true}"#)));
        assert!(would_start(&map_of(r#"{"id": "DA", "from": "sap:1"}"#)));
        assert!(!would_start(&map_of(r#"{"id": "DA", "out": 1, "on": false}"#)));
        assert!(!would_start(&map_of(r#"{"id": "DA", "from": ""}"#)));
        assert!(!would_start(&map_of(r#"{"id": "DA", "out": 2, "name": "X"}"#)));
        assert!(!would_start(&map_of(r#"{"id": "DA", "sap": true}"#)));
    }
}
