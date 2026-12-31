// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The saved DAs: dist.json next to the log of the Tap (WBS_DIST_FILE for another path).
//!
//! Why a separate file: the disk is one job. Used by: lib.rs (`state` loads the file), api.rs (`save` after each
//! POST).

use crate::{valid_id, DistributionAmplifier, OUTPUTS};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Gives the path of dist.json: WBS_DIST_FILE, else next to the log of the Tap.
fn save_path() -> std::path::PathBuf {
    std::env::var("WBS_DIST_FILE").map(Into::into).unwrap_or_else(|_| wbs_log::log_path().with_file_name("dist.json"))
}

/// Reads dist.json. The first time, it takes the DAs from "dist" in discovery.json, where Discovery kept them while
/// this was part of it.
///
/// Why: the DAs of a Tap from before the move must not be lost.
pub(crate) fn load_file() -> BTreeMap<String, DistributionAmplifier> {
    if let Ok(text) = std::fs::read_to_string(save_path()) {
        return serde_json::from_str::<Value>(&text).map(|value| load(&value)).unwrap_or_default();
    }
    let old = std::env::var("WBS_DISCOVERY_FILE").map(Into::into).unwrap_or_else(|_| wbs_log::log_path().with_file_name("discovery.json"));
    let amplifiers = std::fs::read_to_string(old).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).map(|value| load(&value["dist"])).unwrap_or_default();
    if !amplifiers.is_empty() && !cfg!(test) {
        save(&amplifiers);
        wbs_log::information("DISTRIBUTION", &format!("{} DAs taken over from discovery.json", amplifiers.len()));
    }
    amplifiers
}

/// Writes the DAs to dist.json (not in tests). A failure goes to the log.
pub(crate) fn save(amplifiers: &BTreeMap<String, DistributionAmplifier>) {
    if cfg!(test) {
        return;
    }
    if let Err(error) = std::fs::write(save_path(), serde_json::to_string_pretty(&save_json(amplifiers)).unwrap_or_default()) {
        wbs_log::warn("DISTRIBUTION", &format!("save {}: {error}", save_path().display()));
    }
}

/// Reads the DAs from saved JSON (JavaScript Object Notation). It skips an id that is not a DA id. Why: `load_file` and the tests use it.
pub fn load(saved: &Value) -> BTreeMap<String, DistributionAmplifier> {
    let mut amplifiers = BTreeMap::new();
    let Some(object) = saved.as_object() else { return amplifiers };
    for (id, saved_amplifier) in object {
        if !valid_id(id) {
            continue;
        }
        let text_of = |key: &str| saved_amplifier[key].as_str().unwrap_or_default().to_string();
        let mut amplifier = DistributionAmplifier { from: text_of("from"), from_name: text_of("from_name"), sap: saved_amplifier["sap"].as_bool().unwrap_or(true), ravenna: saved_amplifier["ravenna"].as_bool().unwrap_or(false), nmos: saved_amplifier["nmos"].as_bool().unwrap_or(false), ..DistributionAmplifier::default() };
        for output in 0..OUTPUTS {
            amplifier.names[output] = saved_amplifier["names"][output].as_str().unwrap_or_default().to_string();
            amplifier.on[output] = saved_amplifier["on"][output].as_bool().unwrap_or(true);
        }
        amplifiers.insert(id.clone(), amplifier);
    }
    amplifiers
}

/// Gives the DAs as saved JSON. Why: `save` writes it, and the test reads it back.
pub fn save_json(amplifiers: &BTreeMap<String, DistributionAmplifier>) -> Value {
    Value::Object(
        amplifiers.iter()
            .map(|(id, amplifier)| (id.clone(), json!({"from": amplifier.from, "from_name": amplifier.from_name, "sap": amplifier.sap, "ravenna": amplifier.ravenna, "nmos": amplifier.nmos, "names": amplifier.names, "on": amplifier.on})))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_and_loaded() {
        let mut amplifiers = BTreeMap::new();
        let mut amplifier = DistributionAmplifier { from: "sap:x".into(), from_name: "X".into(), ravenna: true, ..DistributionAmplifier::default() };
        amplifier.names[2] = "STUDIO C".into();
        amplifier.on[7] = false;
        amplifiers.insert("DA.4".to_string(), amplifier);
        assert_eq!(load(&save_json(&amplifiers)), amplifiers);
    }
}
