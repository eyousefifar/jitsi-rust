//! Meeting-transition gate for the Colibri2 `conference-modify` flags.
//!
//! Both fixtures still round-trip to their single IQ line, then drive one
//! [`MeetingTable`] that starts empty: the create IQ inserts the meeting id,
//! the expire IQ removes it. The printed MEETING lines assert the transition
//! so the guest run can gate on them verbatim.

use jitsi_protocol::colibri2::{ConferenceModifyIq, MeetingTable};

/// Read a fixture file as text.
fn fixture_text(name: &str) -> String {
    let path = format!(
        "{}/../../analysis/fixtures/colibri2/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read fixture {path}: {error}"))
}

/// Strip the lines that are only `<!-- ... -->` comments (and blank lines).
/// What remains is the XML line the Java test asserts against.
fn fixture_iq_line(name: &str) -> String {
    let text = fixture_text(name);
    let xml_lines: Vec<&str> = text
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !(trimmed.starts_with("<!--") && trimmed.ends_with("-->"))
        })
        .collect();
    assert_eq!(
        xml_lines.len(),
        1,
        "{name}: expected exactly one XML line after stripping comments, found {}",
        xml_lines.len()
    );
    xml_lines[0].to_string()
}

/// Rules of the gate for one fixture: parse the line into a typed model,
/// serialize the model and require byte equality with the line, then return
/// the parsed IQ.
fn round_trip(name: &str) -> ConferenceModifyIq {
    let xml = fixture_iq_line(name);
    let iq = ConferenceModifyIq::from_xml(&xml)
        .unwrap_or_else(|error| panic!("{name}: does not parse: {error}"));
    assert_eq!(
        iq.to_xml(),
        xml,
        "{name}: serialized bytes must equal the fixture line"
    );
    iq
}

/// The MEETING line the guest run gates on for one table state.
fn meeting_line(label: &str, present: bool) -> String {
    format!("MEETING_{label}={}", if present { "present" } else { "absent" })
}

#[test]
fn create_then_expire_transitions_one_meeting() {
    let create_iq = round_trip("conference-modify-create.xml");
    let expire_iq = round_trip("conference-modify-expire.xml");
    assert_eq!(
        create_iq.payload.meeting_id, expire_iq.payload.meeting_id,
        "both fixtures must drive the same meeting id"
    );

    let mut meetings = MeetingTable::new();
    let meeting_id = create_iq.payload.meeting_id.as_str();
    assert!(
        !meetings.contains(meeting_id),
        "the table starts empty"
    );

    meetings.apply(&create_iq.payload);
    let after_create = meeting_line("AFTER_CREATE", meetings.contains(meeting_id));
    println!("{after_create}");
    assert_eq!(
        after_create, "MEETING_AFTER_CREATE=present",
        "create must insert the meeting id"
    );

    meetings.apply(&expire_iq.payload);
    let after_expire = meeting_line("AFTER_EXPIRE", meetings.contains(meeting_id));
    println!("{after_expire}");
    assert_eq!(
        after_expire, "MEETING_AFTER_EXPIRE=absent",
        "expire must remove the meeting id"
    );
}
