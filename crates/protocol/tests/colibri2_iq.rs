//! Round-trip gate for the committed Colibri2 IQ fixtures.
//!
//! Each fixture file is one HTML comment header plus one XML line: the
//! verbatim `expectedXml` literal from `Colibri2IQTest.java` in
//! jitsi-xmpp-extensions. The gate per fixture: strip the comment lines,
//! parse the remaining line into the typed model, serialize the model back
//! and require byte equality with that line, then parse the serialized bytes
//! again and require the same model.

use jitsi_protocol::colibri2::{
    ConferenceModifyIq, Endpoint, ForceMute, IqType, MediaType, PayloadType, Sources, Transport,
};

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
/// serialize the model and require byte equality with the line, then parse
/// the serialized bytes again and require the same model.
fn round_trip(name: &str) -> ConferenceModifyIq {
    let xml = fixture_iq_line(name);
    let iq =
        ConferenceModifyIq::from_xml(&xml).unwrap_or_else(|error| panic!("{name}: does not parse: {error}"));
    let serialized = iq.to_xml();
    assert_eq!(
        serialized, xml,
        "{name}: serialized bytes must equal the fixture line"
    );
    let reparsed = ConferenceModifyIq::from_xml(&serialized)
        .unwrap_or_else(|error| panic!("{name}: serialized form does not parse: {error}"));
    assert_eq!(reparsed, iq, "{name}: model must survive serialize and parse");
    iq
}

#[test]
fn conference_modify_create_round_trips() {
    let iq = round_trip("conference-modify-create.xml");
    // The serialized form keeps the redundant namespace on <endpoint>, as the
    // reference Java output does.
    assert!(
        iq.to_xml()
            .contains("<endpoint xmlns='jitsi:colibri2' id='bd9b6765' stats-id='Jayme-Clv'>"),
        "endpoint must re-declare xmlns='jitsi:colibri2'"
    );
}

#[test]
fn conference_modify_expire_round_trips() {
    let iq = round_trip("conference-modify-expire.xml");
    assert_eq!(iq.payload.expire, Some(true));
    assert_eq!(iq.payload.create, None);
    assert_eq!(iq.payload.name, None);
    assert!(iq.payload.endpoints.is_empty());
}

#[test]
fn create_fixture_covers_the_typed_fields() {
    let iq = round_trip("conference-modify-create.xml");

    // iq envelope
    assert_eq!(iq.id, "id");
    assert_eq!(iq.iq_type, IqType::Get);

    // conference-modify attributes
    let modify = &iq.payload;
    assert_eq!(modify.meeting_id, "88ff288c-5eeb-4ea9-bc2f-93ea38c43b78");
    assert_eq!(modify.name.as_deref(), Some("myconference@jitsi.example"));
    assert_eq!(modify.create, Some(true));
    assert_eq!(modify.expire, None);

    // endpoint attributes
    let endpoint: &Endpoint = modify.endpoints.first().expect("one endpoint");
    assert_eq!(endpoint.id, "bd9b6765");
    assert_eq!(endpoint.stats_id.as_deref(), Some("Jayme-Clv"));

    // media and audio payload type
    let media = endpoint.media.first().expect("one media element");
    assert_eq!(media.media_type, MediaType::Audio);
    let payload_type: &PayloadType = media.payload_types.first().expect("one payload type");
    assert_eq!(payload_type.name.as_deref(), Some("opus"));
    assert_eq!(payload_type.clockrate, Some(48000));
    assert_eq!(payload_type.channels, Some(2));

    // transport with ice-controlling and the empty sctp element
    let transport: &Transport = endpoint.transport.as_ref().expect("transport");
    assert_eq!(transport.ice_controlling, Some(true));
    assert!(transport.sctp.is_some(), "the empty <sctp/> must parse");

    // media source and its ssrc
    let sources: &Sources = endpoint.sources.as_ref().expect("sources");
    let media_source = sources.media_sources.first().expect("one media source");
    assert_eq!(media_source.media_type, MediaType::Video);
    assert_eq!(media_source.id, "bd9b6765-v1");
    assert_eq!(media_source.ssrcs.first().expect("one ssrc").ssrc, 803354056);

    // force-mute audio and video
    let force_mute: &ForceMute = endpoint.force_mute.as_ref().expect("force-mute");
    assert!(force_mute.audio);
    assert!(force_mute.video);

    // capabilities
    let names: Vec<&str> = endpoint
        .capabilities
        .iter()
        .map(|capability| capability.name.as_str())
        .collect();
    assert_eq!(names, vec!["cap1", "cap2"]);

    // initial-last-n
    let initial_last_n = endpoint.initial_last_n.as_ref().expect("initial-last-n");
    assert_eq!(initial_last_n.value, 13);
}
