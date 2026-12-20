// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The SDP (Session Description Protocol) of each output of a DA: the SDP of the source again, with its own session id, its name, the distribution
//! in i=, and the signal path carried on.
//!
//! Why a separate file: the SDP text is pure, with no state or network. The tests check it alone. Used by: lib.rs
//! (`wanted`).

use crate::{label, wrap_id};
use wbs_sdp as sdp;

/// Gives the SDP of the source again, as output `k` of DA `id`: its own session id, the distribution in i=, and the
/// name `name`.
///
/// Why: a receiver must see eight sessions with their own names, all on the same stream.
///
/// ```
/// let source = "v=0\r\no=- 1 1 IN IP4 192.0.2.1\r\ns=DESK\r\nc=IN IP4 239.0.0.1/32\r\nt=0 0\r\n\
///            m=audio 5004 RTP/AVP 97\r\na=rtpmap:97 L24/48000/2\r\n";
/// // Outputs 1 and 2 of the first DA: the same multicast, two names, two sessions.
/// let first_copy = wbs_dist::copy_sdp(source, "DESK", "DA", 0, "STUDIO A");
/// let second_copy = wbs_dist::copy_sdp(source, "DESK", "DA", 1, "STUDIO B");
/// assert!(first_copy.contains("s=STUDIO A") && second_copy.contains("s=STUDIO B"));
/// assert!(first_copy.contains("239.0.0.1") && second_copy.contains("239.0.0.1"));
/// assert_ne!(first_copy.lines().find(|line| line.starts_with("o=")), second_copy.lines().find(|line| line.starts_with("o=")));
/// ```
pub fn copy_sdp(source: &str, source_name: &str, id: &str, output: usize, name: &str) -> String {
    let homogenized = sdp::homogenize(source);
    let session = sdp::fnv(&format!("{}:{}", sdp::host_name(), wrap_id(id, output)));
    let first_media = homogenized.lines().position(|line| line.starts_with("m=")).unwrap_or(usize::MAX);
    let tag = format!("Distributed by {} OUT {} from {source_name}", label(id), output + 1);
    let mut had_information = false;
    let mut lines: Vec<String> = homogenized
        .lines()
        .enumerate()
        .map(|(index, line)| {
            if let Some(origin) = line.strip_prefix("o=") {
                let mut fields: Vec<&str> = origin.split(' ').collect();
                let session_text = session.to_string();
                if fields.len() >= 2 {
                    fields[1] = &session_text;
                }
                format!("o={}", fields.join(" "))
            } else if line.starts_with("i=") && index < first_media && !had_information {
                had_information = true;
                format!("{line} · {tag}")
            } else {
                line.to_string()
            }
        })
        .collect();
    if !had_information {
        lines.push(format!("i={tag}")); // homogenize puts it after s=, before the media.
        let media = lines.iter().position(|line| line.starts_with("m=")).unwrap_or(lines.len());
        let information = lines.pop().unwrap();
        lines.insert(media, information);
    }
    add_path_step(&mut lines, source_name, &tag);
    sdp::rename(&lines.join("\r\n"), name)
}

/// Adds the DA to the signal path (a=x-wbs-path / a=x-wbs-step, as the transmitters of the Tap write it): the path of
/// the source, then this copy. A source with no path (from the network) starts the path where it was received.
///
/// Why: the path view shows where each flow comes from.
fn add_path_step(lines: &mut Vec<String>, source_name: &str, tag: &str) {
    let first_media = lines.iter().position(|line| line.starts_with("m=")).unwrap_or(lines.len());
    let mut steps: Vec<String> = Vec::new();
    match lines[..first_media].iter().position(|line| line.starts_with("a=x-wbs-path:")) {
        Some(place) => lines[place].push_str(&format!(" → {tag}")),
        None => {
            let group = lines.iter().find_map(|line| line.strip_prefix("c=IN IP4 ")).map(|address| address.split('/').next().unwrap_or(address).to_string()).unwrap_or_default();
            let port = lines.iter().find_map(|line| line.strip_prefix("m=audio ")).and_then(|rest| rest.split(' ').next()).unwrap_or("").to_string();
            let received = format!("Received: AES67 stream \"{source_name}\" at {group}:{port}");
            lines.insert(first_media, format!("a=x-wbs-path:{received} → {tag}"));
            steps.push(received);
        }
    }
    steps.push(tag.to_string());
    let media_start = lines.iter().position(|line| line.starts_with("m=")).unwrap_or(lines.len());
    let last_path_line = lines[..media_start].iter().rposition(|line| line.starts_with("a=x-wbs-step:") || line.starts_with("a=x-wbs-path:")).unwrap_or(media_start);
    let step_count = lines[..media_start].iter().filter(|line| line.starts_with("a=x-wbs-step:")).count();
    for (offset, step) in steps.into_iter().enumerate() {
        lines.insert(last_path_line + 1 + offset, format!("a=x-wbs-step:{} {step}", step_count + offset + 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::SOURCE_SDP;

    #[test]
    fn same_stream_new_sdp() {
        let first_copy = copy_sdp(SOURCE_SDP, "32ME STREAM", "DA", 0, "STUDIO A");
        let second_copy = copy_sdp(SOURCE_SDP, "32ME STREAM", "DA", 1, "STUDIO B");
        // The same stream.
        for copy in [&first_copy, &second_copy] {
            let facts = sdp::facts(copy);
            assert_eq!((facts.group.as_deref(), facts.port, facts.channels), (Some("239.1.1.1"), Some(5004), Some(8)));
        }
        // Its own name, its own session, the distribution in the session i= (the media i= does not change).
        assert_eq!(sdp::field(&first_copy, "s"), Some("STUDIO A"));
        assert_ne!(sdp::field(&first_copy, "o"), sdp::field(SOURCE_SDP, "o"));
        assert_ne!(sdp::field(&first_copy, "o"), sdp::field(&second_copy, "o"));
        assert!(sdp::field(&first_copy, "o").unwrap().ends_with(" 7 IN IP4 10.0.0.9"));
        assert_eq!(sdp::field(&first_copy, "i"), Some("Source: desk · Distributed by M605N OUT 1 from 32ME STREAM"));
        assert!(first_copy.contains("i=media info"));
        // No session i= in the source: one is made, before the media.
        let bare = SOURCE_SDP.replace("i=Source: desk\r\n", "");
        let bare_copy = copy_sdp(&bare, "32ME STREAM", "DA.3", 7, "X");
        assert_eq!(sdp::field(&bare_copy, "i"), Some("Distributed by M605N.3 OUT 8 from 32ME STREAM"));
        assert!(bare_copy.find("i=Distributed").unwrap() < bare_copy.find("m=").unwrap());
        // The path: a source from the network starts where it was received, then the copy.
        assert!(first_copy.contains("a=x-wbs-path:Received: AES67 stream \"32ME STREAM\" at 239.1.1.1:5004 → Distributed by M605N OUT 1"), "{first_copy}");
        assert!(first_copy.contains("a=x-wbs-step:1 Received: AES67 stream \"32ME STREAM\" at 239.1.1.1:5004\r\na=x-wbs-step:2 Distributed by M605N OUT 1"), "{first_copy}");
        // A source with a path: the path continues.
        let pathed = SOURCE_SDP.replace("t=0 0\r\n", "t=0 0\r\na=x-wbs-path:Tone → Sent\r\na=x-wbs-step:1 Tone\r\na=x-wbs-step:2 Sent\r\n");
        let pathed_copy = copy_sdp(&pathed, "32ME STREAM", "DA.2", 2, "Out");
        assert!(pathed_copy.contains("a=x-wbs-path:Tone → Sent → Distributed by M605N.2 OUT 3"), "{pathed_copy}");
        assert!(pathed_copy.contains("a=x-wbs-step:2 Sent\r\na=x-wbs-step:3 Distributed by M605N.2 OUT 3"), "{pathed_copy}");
    }
}
