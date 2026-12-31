// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M605N, DISTRIBUTION (the DISTRIBUTION tab of the XTM (Ward-Beck XTM console)): distribution amplifiers for streams. A DA takes one stream of any
//! width (1 … 64 channels: a SAP (Session Announcement Protocol) or RAVENNA (RAVENNA audio-over-IP technology) stream on the network, or one of the transmitters of this Tap), and makes
//! eight outputs of it.
//!
//! The user request (user, 2026-12-04): "takes in a single n channel wide stream and makes n copies … so 8 `outs` …
//! with new names … they are really the same stream … but with new SDPs over top of them".
//!
//! Thus no audio is copied. Each output is the SDP (Session Description Protocol) of the source, announced again (the wrapped pseudo devices of
//! Discovery, through its service: put_owned / owned, owner "dist"). It has the same c= group and m= port, with:
//!
//! ```text
//!   s=  the name of the output (default "<source> <n>"; the user can name it)
//!   o=  its own session id, so a receiver sees eight sessions, not one
//!   i=  the i= of the source, then "Distributed by M605N.2 OUT 3 from <source>"
//! ```
//!
//! It goes on SAP and / or RAVENNA and / or NMOS (Networked Media Open Specifications) (the three keys of the DA). An output is never a "double" of its own
//! source (that is the purpose). A RAVENNA name that another device uses is still a double. When the SDP of the
//! source changes, its outputs are announced again. When the source is gone, they are withdrawn.
//!
//! ```text
//! GET  /api/dist                 {`das`: {DA: {…, `outs`: [8]}}, sources: [...], `outs`: 8}
//! POST /api/dist {id, from?: <source key> | "", sap?, ravenna?, nmos?}
//!                {id, out: 1…8, name?: text ("" = the default), on?: `bool`}
//! ```
//! The ids are DA, DA.2 … DA.99 (the rack: DA … DA.10). A person reads them as M605N, M605N.2 … ([`label`]). The Tap keeps them in dist.json next to the log. The first
//! time, it takes them from "dist" in discovery.json, where they were while this was part of Discovery.
//!
//! The face is web/ of this repository (the DISTRIBUTION tab of the XTM). This crate is its Audio Tap plugin, built in the
//! workspace of the Tap (modules/SUB MODULE - Distribution.WBSps.ca/rust).
//!
//! Files: this file holds the DAs, the sources and the sync to Discovery. copy.rs makes the SDP of each output.
//! api.rs answers /api/dist. store.rs keeps dist.json. plugin.rs plugs it all into the Tap.

mod api;
mod copy;
pub mod plugin;
mod store;
pub use api::{control, devices, status, would_start};
pub use copy::copy_sdp;
pub use plugin::plug;
pub use store::{load, save_json};

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use wbs_plugin::services;

/// The owner name of the outputs of the DAs in Discovery. Why: Discovery keeps the outputs of each owner apart.
pub(crate) const OWNER: &str = "dist";

/// The number of outputs of each DA.
pub const OUTPUTS: usize = 8;
/// The ids of the ten DAs in the DISTRIBUTION rack. Why: the rack always shows these ten.
pub const RACK: [&str; 10] = ["DA", "DA.2", "DA.3", "DA.4", "DA.5", "DA.6", "DA.7", "DA.8", "DA.9", "DA.10"];

/// One DA: its source, its three announce keys, and the name and switch of each output.
///
/// Why: the Tap keeps this state; the outputs on the wire come from it.
#[derive(Clone, Debug, PartialEq)]
pub struct DistributionAmplifier {
    /// A network key ("sap:…", "ravenna:…") or "mine:<flow id>"; "" for no source.
    pub from: String,
    /// The name of the source when it was last heard (shown while it is gone).
    pub from_name: String,
    /// Announce the outputs on SAP.
    pub sap: bool,
    /// Announce the outputs on RAVENNA.
    pub ravenna: bool,
    /// Announce the outputs on NMOS.
    pub nmos: bool,
    /// The name of each output ("" = the default).
    pub names: [String; OUTPUTS],
    /// The on switch of each output.
    pub on: [bool; OUTPUTS],
    /// Why the DA has no outputs now (its source is not heard), or None.
    pub error: Option<String>,
}

/// A DA with no source, SAP on, all outputs on. Why: a DA that the user did not set yet.
impl Default for DistributionAmplifier {
    fn default() -> DistributionAmplifier {
        DistributionAmplifier { from: String::new(), from_name: String::new(), sap: true, ravenna: false, nmos: false, names: Default::default(), on: [true; OUTPUTS], error: None }
    }
}

/// Gives the DAs under their lock, and loads them from the disk on the first call.
pub(crate) fn state() -> MutexGuard<'static, BTreeMap<String, DistributionAmplifier>> {
    static AMPLIFIERS: OnceLock<Mutex<BTreeMap<String, DistributionAmplifier>>> = OnceLock::new();
    AMPLIFIERS.get_or_init(|| Mutex::new(store::load_file())).lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Tells if `id` is a DA id: DA, DA.2 … DA.99. Why: the API (Application Programming Interface) and the loader refuse other ids.
pub fn valid_id(id: &str) -> bool {
    let mut parts = id.split('.');
    parts.next() == Some("DA") && parts.next().is_none_or(|suffix| (2..100u32).any(|copy| copy.to_string() == suffix)) && parts.next().is_none()
}

/// Gives what a person reads for a DA id: the model number of the face, "DA.2" → "M605N.2".
///
/// Why: the ids are kept in dist.json and called by clients, so they stay; the labels follow the face.
pub fn label(id: &str) -> String {
    id.strip_prefix("DA").map_or_else(|| id.to_string(), |suffix| format!("M605N{suffix}"))
}

/// Gives the id of the wrapped stream of an output: "DA.2/3". Why: Discovery and the session id use it.
pub fn wrap_id(id: &str, output: usize) -> String {
    format!("{id}/{}", output + 1)
}

/// Gives the default name of an output: "<source> <n>", or "OUT <n>" with no source.
pub fn default_name(source_name: &str, output: usize) -> String {
    format!("{} {}", if source_name.is_empty() { "OUT" } else { source_name }, output + 1)
}

/// Cleans a name from the user: no control characters, trimmed, at most 64 characters. None when empty.
pub(crate) fn clean_name(raw: &str) -> Option<String> {
    let name: String = raw.chars().filter(|character| !character.is_control()).collect::<String>().trim().chars().take(64).collect();
    (!name.is_empty()).then_some(name)
}

/// A stream that a DA can take: its key, name, protocol and SDP.
#[derive(Clone)]
pub struct Source {
    /// The key: "sap:…", "ravenna:…" or "mine:<flow id>".
    pub key: String,
    /// The name of the stream.
    pub name: String,
    /// The protocol: sap, ravenna, … or "mine".
    pub protocol: String,
    /// The SDP of the stream.
    pub sdp: String,
}

/// Gives each stream that a DA can take: the streams on the network (with an SDP, by name, from Discovery), then the
/// transmitters of this Tap.
///
/// Why: the picks of the face and the sync use the same list.
pub fn sources() -> Vec<Source> {
    let mut sources: Vec<Source> = services::discovery()
        .sources()
        .iter()
        .filter_map(|stream| {
            Some(Source { key: stream["key"].as_str()?.to_string(), name: stream["name"].as_str().unwrap_or_default().to_string(), protocol: stream["protocol"].as_str().unwrap_or_default().to_string(), sdp: stream["sdp"].as_str()?.to_string() })
        })
        .collect();
    let status = services::aes67().status();
    if let Some(transmitters) = status["transmitters"].as_array() {
        sources.extend(transmitters.iter().filter_map(|transmitter| {
            Some(Source {
                key: format!("mine:{}", transmitter["flow_id"].as_str()?),
                name: transmitter["name"].as_str().unwrap_or_default().to_string(),
                protocol: "mine".into(),
                sdp: transmitter["sdp"].as_str().filter(|text| !text.is_empty())?.to_string(),
            })
        }));
    }
    sources
}

/// Gives the outputs of the DAs that Discovery must announce, and sets the error of each DA, from the streams heard
/// now. Why: `sync` sends this list to Discovery.
fn wanted(amplifiers: &mut BTreeMap<String, DistributionAmplifier>, heard_sources: &[Source]) -> Vec<Value> {
    let mut outputs = Vec::new();
    for (id, amplifier) in amplifiers.iter_mut() {
        let source = heard_sources.iter().find(|candidate| !amplifier.from.is_empty() && candidate.key == amplifier.from);
        amplifier.error = match source {
            None if !amplifier.from.is_empty() => Some(format!("{} is not heard", if amplifier.from_name.is_empty() { &amplifier.from } else { &amplifier.from_name })),
            _ => None,
        };
        let Some(stream) = source else { continue };
        if stream.name != amplifier.from_name {
            amplifier.from_name = stream.name.clone();
        }
        for output in (0..OUTPUTS).filter(|&candidate| amplifier.on[candidate]) {
            let name = if amplifier.names[output].is_empty() { default_name(&stream.name, output) } else { amplifier.names[output].clone() };
            outputs.push(json!({
                "id": wrap_id(id, output), "name": name, "from": amplifier.from, "src": stream.name,
                "sdp": copy_sdp(&stream.sdp, &stream.name, id, output, &name),
                "sap": amplifier.sap, "ravenna": amplifier.ravenna, "nmos": amplifier.nmos,
            }));
        }
    }
    outputs
}

/// Gives Discovery the outputs as they must be now. Discovery makes, renames, announces again or withdraws them.
///
/// Why: the outputs must follow their sources and the settings.
pub(crate) fn sync() {
    // Look up the sources only when a DA takes one (the lookup is most of the cost: the SDP of each transmitter).
    let any = state().values().any(|amplifier| !amplifier.from.is_empty());
    let heard_sources = if any { sources() } else { Vec::new() };
    let mut outputs = {
        let mut amplifiers = state();
        wanted(&mut amplifiers, &heard_sources)
    };
    // The install profile and TEST MODE (Tap #10): a Tap that must not transmit, or with TEST MODE off, announces no
    // output (the settings stay, and come back as they were left).
    if wbs_common::profile::refuse_test_signal().is_some() {
        outputs.clear();
    }
    services::discovery().put_owned(OWNER, outputs);
}

/// Gives Discovery the outputs that can be on the wire now. Why: plugin.rs calls it when the profile or TEST MODE
/// changes.
pub fn resync() {
    sync();
}

/// Starts the thread that keeps the outputs on their sources: each second, it gives Discovery the outputs to
/// announce. (Discovery itself waits for the start of its SAP before it puts anything on the wire.)
///
/// Why: a source can change or go away at any time.
pub fn start() {
    wbs_plugin::spawn_named("da-outputs", || {
        let mut seconds_since_sync = u32::MAX;
        while !wbs_common::is_shutting_down() {
            std::thread::sleep(Duration::from_secs(1));
            // Asleep (wbs_common::demand): what is on the wire stays; the check is each 30 s, not each second.
            seconds_since_sync = seconds_since_sync.saturating_add(1);
            if wbs_common::demand::awake() || seconds_since_sync >= 30 {
                seconds_since_sync = 0;
                sync();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use wbs_sdp as sdp;

    pub(crate) const SOURCE_SDP: &str = "v=0\r\no=- 1234 7 IN IP4 10.0.0.9\r\ns=32ME STREAM\r\ni=Source: desk\r\nc=IN IP4 239.1.1.1/32\r\nt=0 0\r\nm=audio 5004 RTP/AVP 97\r\ni=media info\r\na=rtpmap:97 L24/48000/8\r\n";

    #[test]
    fn ids() {
        assert!(valid_id("DA") && valid_id("DA.10") && valid_id("DA.99"));
        assert!(!valid_id("DA.1") && !valid_id("DB") && !valid_id("DA.2.3") && !valid_id("DA.100"));
        assert!(["DA.02", "DA.+2", "DA.002", "DA."].iter().all(|id| !valid_id(id)), "one spelling for each");
        assert_eq!(wrap_id("DA.2", 2), "DA.2/3");
        assert_eq!((label("DA"), label("DA.10")), ("M605N".to_string(), "M605N.10".to_string()));
        assert_eq!(default_name("32ME STREAM", 0), "32ME STREAM 1");
    }

    #[test]
    fn outputs_wanted() {
        let mut amplifiers = BTreeMap::new();
        let mut amplifier = DistributionAmplifier { from: "sap:x".into(), ..DistributionAmplifier::default() };
        amplifier.on[1] = false;
        amplifier.names[2] = "STUDIO C".into();
        amplifiers.insert("DA.2".to_string(), amplifier);
        amplifiers.insert("DA.3".to_string(), DistributionAmplifier { from: "sap:gone".into(), from_name: "GONE".into(), ..DistributionAmplifier::default() });
        let heard_sources = [Source { key: "sap:x".into(), name: "32ME STREAM".into(), protocol: "sap".into(), sdp: SOURCE_SDP.into() }];
        let outputs = wanted(&mut amplifiers, &heard_sources);
        assert_eq!(outputs.len(), OUTPUTS - 1);
        assert_eq!(outputs[0]["id"], "DA.2/1");
        assert_eq!(outputs[0]["name"], "32ME STREAM 1");
        assert_eq!(outputs[1]["id"], "DA.2/3");
        assert_eq!(outputs[1]["name"], "STUDIO C");
        assert_eq!(sdp::field(outputs[1]["sdp"].as_str().unwrap(), "s"), Some("STUDIO C"));
        assert_eq!(amplifiers["DA.3"].error.as_deref(), Some("GONE is not heard"));
        assert_eq!(amplifiers["DA.2"].error, None);
    }
}