// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Announces one stream two times: the same multicast, two names, two sessions.

use wbs_dist::copy_sdp;

fn main() {
    let source = "v=0\r\no=- 1 1 IN IP4 192.0.2.1\r\ns=DESK\r\nc=IN IP4 239.0.0.1/32\r\nt=0 0\r\n\
                  m=audio 5004 RTP/AVP 97\r\na=rtpmap:97 L24/48000/2\r\n";
    // outputs 1 and 2 of the first DA
    let first_copy = copy_sdp(source, "DESK", "DA", 0, "STUDIO A");
    let second_copy = copy_sdp(source, "DESK", "DA", 1, "STUDIO B");
    assert!(first_copy.contains("239.0.0.1") && second_copy.contains("239.0.0.1"));
    println!("{first_copy}\n{second_copy}");
}
