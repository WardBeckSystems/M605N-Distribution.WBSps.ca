// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Plugs DISTRIBUTION into the Tap: /api/dist, the devices and the parameters. At the start, it keeps the outputs of
//! the DAs on the wire (through the service of Discovery).
//!
//! Why a separate file: the plugin contract of the Tap (`wbs_plugin`) is one job. Used by: lib.rs (`plug`).

use wbs_plugin::reply::{loads_object, refused};
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The DISTRIBUTION plugin. Why: the Tap host routes /api/dist to it.
struct DistributionPlugin;

/// The routes, devices and start of DISTRIBUTION. Why: the Tap host calls these.
impl Plugin for DistributionPlugin {
    wbs_plugin::endpoints!();
    /// The plugin name: "dist".
    fn name(&self) -> &'static str {
        "dist"
    }
    /// The DAs. Why: GET /api/plugins lists them.
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }
    /// Starts the sync, and follows the install profile.
    fn start(&self) {
        // The profile switches transmit, or the user switches TEST MODE: the outputs are withdrawn at once, or
        // announced again as they were.
        wbs_common::profile::on_change(|old, new| {
            if old.test_signal() != new.test_signal() {
                crate::resync();
            }
        });
        crate::start();
    }
    /// Answers GET /api/dist.
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        (path == "/api/dist").then(|| Ok(json_reply(&crate::status())))
    }
    /// Answers POST /api/dist. A Tap that must not transmit, or with TEST MODE off, refuses a body that starts an
    /// output.
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/dist").then(|| {
            let request = loads_object(body)?;
            if let Some(why) = wbs_common::profile::refuse_test_signal().filter(|_| crate::would_start(&request)) {
                return Ok(refused(&why));
            }
            crate::control(&request).map(|reply| json_reply(&reply))
        })
    }
}

/// Plugs DISTRIBUTION into the host. Why: the Tap calls each plugin at the start.
pub fn plug() {
    wbs_plugin::register(&DistributionPlugin);
    wbs_plugin::params::declare(parameters());
}

/// Gives the parameters of the DISTRIBUTION rack for the registry (`wbs_plugin::params`): each DA of the rack
/// (dist/<n>/…: its source, its SAP (Session Announcement Protocol) / RAVENNA (RAVENNA audio-over-IP
/// technology) / NMOS (Networked Media Open Specifications) keys) and its eight outputs (dist/<n>/out/<k>/…).
///
/// Why: IS-07, IS-12, the API (Application Programming Interface) card and LOGIC read and set the DAs through these parameters.
pub fn parameters() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    const PLUGIN: &str = "dist";
    const ENDPOINT: &str = "/api/dist";
    let mut parameters = Vec::new();
    for (place, id) in crate::RACK.iter().enumerate() {
        let (path, pointer, label) = (format!("dist/{}", place + 1), format!("/das/{id}"), crate::label(id));
        let body_for = |key: &str| format!(r#"{{"id": "{id}", "{key}": $v}}"#);
        parameters.push(Parameter::text(PLUGIN, format!("{path}/input"), format!("{label} · INPUT")).read(ENDPOINT, format!("{pointer}/from")).write(ENDPOINT, body_for("from")).on_air());
        for (key, word) in [("sap", "SAP"), ("ravenna", "RAVENNA"), ("nmos", "NMOS")] {
            parameters.push(Parameter::boolean(PLUGIN, format!("{path}/{key}"), format!("{label} · {word}")).read(ENDPOINT, format!("{pointer}/{key}")).write(ENDPOINT, body_for(key)).on_air());
        }
        for output in 1..=crate::OUTPUTS {
            let (output_path, output_label, output_pointer) = (format!("{path}/out/{output}"), format!("{label} OUT {output}"), format!("{pointer}/outs/{}", output - 1));
            let output_body_for = |key: &str| format!(r#"{{"id": "{id}", "out": {output}, "{key}": $v}}"#);
            parameters.push(Parameter::boolean(PLUGIN, format!("{output_path}/on"), format!("{output_label} · ON")).read(ENDPOINT, format!("{output_pointer}/on")).write(ENDPOINT, output_body_for("on")).on_air());
            parameters.push(Parameter::text(PLUGIN, format!("{output_path}/name"), format!("{output_label} · NAME")).read(ENDPOINT, format!("{output_pointer}/name")).write(ENDPOINT, output_body_for("name")));
        }
    }
    parameters
}

#[cfg(test)]
mod tests {
    use wbs_common::profile::{self, Profile};
    use wbs_plugin::{Plugin, Reply};

    #[test]
    fn devices_list_the_rack() {
        let devices = super::DistributionPlugin.devices();
        let ids: Vec<&str> = devices.iter().take(crate::RACK.len()).map(|device| device.id.as_str()).collect();
        assert_eq!(ids, crate::RACK);
        assert_eq!(devices[1].label, "M605N.2", "the label follows the face, the id stays");
        assert_eq!(devices[1].kind, "distribution-amp");
        let outputs = devices[1].extra["outs"].as_array().unwrap();
        assert_eq!(outputs.len(), crate::OUTPUTS);
        assert_eq!(outputs[2]["id"], "DA.2/3");
    }

    #[test]
    fn listen_refuses_an_output_on_but_not_off() {
        let _serial_guard = profile::serial();
        profile::set_unsaved(Profile::Listen);
        let status_of = |result: Option<wbs_plugin::RouteResult>| match result {
            Some(Ok(Reply::Json(status, _))) => status,
            Some(Ok(_)) => 200,
            Some(Err(error)) => panic!("{error}"),
            None => 404,
        };
        assert_eq!(status_of(super::DistributionPlugin.post("/api/dist", r#"{"id": "DA", "out": 1, "on": true}"#)), 409);
        assert_eq!(status_of(super::DistributionPlugin.post("/api/dist", r#"{"id": "DA", "out": 1, "on": false}"#)), 200);
        assert_eq!(crate::status()["das"]["DA"]["outs"][0]["on"], false, "the stop went through");
        assert!(crate::status()["refused"].as_str().unwrap().contains("listen"));
        profile::set_unsaved(Profile::Full);
    }

    /// Checks that TEST MODE off refuses an output on in a full profile, with the reason of the yellow dot alarm.
    /// Why: Tap #10, the DA outputs are test transmitters.
    #[test]
    fn test_mode_off_refuses_an_output_on() {
        let _serial_guard = profile::serial();
        profile::set_unsaved(Profile::Full);
        profile::set_test_mode_unsaved(false);
        match super::DistributionPlugin.post("/api/dist", r#"{"id": "DA", "out": 1, "on": true}"#) {
            Some(Ok(Reply::Json(409, bytes))) => assert!(String::from_utf8_lossy(&bytes).contains(profile::TEST_MODE_OFF)),
            _ => panic!("409 expected"),
        }
        assert_eq!(crate::status()["refused"], profile::TEST_MODE_OFF);
        profile::set_test_mode_unsaved(true);
        assert!(crate::status()["refused"].is_null());
        profile::set_test_mode_unsaved(false);
    }

    #[test]
    fn every_parameter_reads_a_value_and_its_body_parses() {
        let status = crate::status();
        for parameter in super::parameters() {
            let (_, pointer) = parameter.get.as_ref().unwrap();
            assert!(status.pointer(pointer).is_some(), "{} reads nothing at {pointer}", parameter.path);
            let probe = match &parameter.kind {
                wbs_plugin::params::Kind::Text => serde_json::json!(""),
                _ => serde_json::json!(0),
            };
            parameter.body(&probe).unwrap_or_else(|error| panic!("{error}"));
        }
    }
}
