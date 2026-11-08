//! Typed model and XML codec for the Colibri2 `conference-modify` IQ.
//!
//! Colibri2 is the conference-control protocol of the Jitsi Videobridge. This
//! module covers the slice exercised by the committed fixtures under
//! `analysis/fixtures/colibri2/`: the `iq` envelope (`jabber:client`), the
//! `conference-modify` element (`jitsi:colibri2`) with its `meeting-id`,
//! `name`, `create` and `expire` attributes, and the `endpoint` detail —
//! media with RTP payload types, ICE transport with an empty `sctp` element,
//! media sources with SSRCs, force-mute, capabilities, and initial-last-N.
//!
//! On top of the codec the module carries a [`MeetingTable`], the slice of
//! bridge state those flags drive: applying a parsed `conference-modify`
//! with `create='true'` inserts the meeting id, one with `expire='true'`
//! removes it, and anything else leaves the table unchanged.
//!
//! Serialization is byte-compatible with the reference Java output (the
//! `expectedXml` literals in `Colibri2IQTest.java` of jitsi-xmpp-extensions):
//! attributes are written in canonical order with single quotes, and both
//! `conference-modify` and `endpoint` re-declare `xmlns='jitsi:colibri2'` on
//! the wire. The redundant namespace on `endpoint` matches the reference
//! output on purpose.
//!
//! The parser is strict: it accepts exactly the elements and attributes the
//! fixtures use. Unknown attributes and unknown child elements are errors.

use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use quick_xml::escape::escape;
use quick_xml::events::attributes::Attribute;
use quick_xml::events::{BytesEnd, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

/// Namespace of the Colibri2 protocol elements.
pub const COLIBRI2_XMLNS: &str = "jitsi:colibri2";
/// Namespace of the XMPP client stanza envelope.
pub const CLIENT_XMLNS: &str = "jabber:client";
/// Namespace of the Jingle RTP media and payload-type elements.
pub const RTP_XMLNS: &str = "urn:xmpp:jingle:apps:rtp:1";
/// Namespace of the Jingle source-specific media attributes.
pub const SSMA_XMLNS: &str = "urn:xmpp:jingle:apps:rtp:ssma:0";

/// A parse or serialization failure.
#[derive(Debug)]
pub enum Error {
    /// The input is not well-formed XML.
    Xml(quick_xml::Error),
    /// The XML is well formed but does not match the Colibri2 model.
    Parse(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Xml(source) => write!(f, "malformed XML: {source}"),
            Error::Parse(message) => write!(f, "not a valid conference-modify IQ: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Xml(source) => Some(source),
            Error::Parse(_) => None,
        }
    }
}

impl From<quick_xml::Error> for Error {
    fn from(source: quick_xml::Error) -> Self {
        Error::Xml(source)
    }
}

/// Result alias for the Colibri2 codec.
pub type Result<T> = std::result::Result<T, Error>;

/// Type of an XMPP `iq` stanza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IqType {
    /// `get` — query for information.
    Get,
    /// `set` — change state.
    Set,
    /// `result` — reply to a `get` or a `set`.
    Result,
    /// `error` — the stanza failed.
    Error,
}

impl IqType {
    fn as_str(self) -> &'static str {
        match self {
            IqType::Get => "get",
            IqType::Set => "set",
            IqType::Result => "result",
            IqType::Error => "error",
        }
    }
}

impl FromStr for IqType {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "get" => Ok(IqType::Get),
            "set" => Ok(IqType::Set),
            "result" => Ok(IqType::Result),
            "error" => Ok(IqType::Error),
            _ => Err(Error::Parse(format!(
                "invalid iq type '{value}' (expected one of get, set, result, error)"
            ))),
        }
    }
}

/// Media kind carried by a `media` element or named by a `media-source`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    /// Audio media.
    Audio,
    /// Video media.
    Video,
}

impl MediaType {
    fn as_str(self) -> &'static str {
        match self {
            MediaType::Audio => "audio",
            MediaType::Video => "video",
        }
    }
}

impl FromStr for MediaType {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "audio" => Ok(MediaType::Audio),
            "video" => Ok(MediaType::Video),
            _ => Err(Error::Parse(format!(
                "invalid media type '{value}' (expected audio or video)"
            ))),
        }
    }
}

/// An XMPP `iq` stanza that carries a `conference-modify` payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConferenceModifyIq {
    /// Stanza id (`id` attribute of `iq`).
    pub id: String,
    /// Stanza type (`type` attribute of `iq`).
    pub iq_type: IqType,
    /// The Colibri2 payload.
    pub payload: ConferenceModify,
}

/// The `conference-modify` element: create or expire a conference and manage
/// its endpoints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConferenceModify {
    /// Identifier of the meeting the IQ applies to.
    pub meeting_id: String,
    /// JID of the conference room (`name` attribute), when present.
    pub name: Option<String>,
    /// The `create` flag, when present.
    pub create: Option<bool>,
    /// The `expire` flag, when present.
    pub expire: Option<bool>,
    /// The `endpoint` elements carried by the IQ.
    pub endpoints: Vec<Endpoint>,
}

/// The `endpoint` element: one bridge participant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    /// Endpoint id (`id` attribute).
    pub id: String,
    /// Human-readable endpoint name in client stats (`stats-id` attribute).
    pub stats_id: Option<String>,
    /// The `media` elements with RTP payload types.
    pub media: Vec<Media>,
    /// The `transport` element with ICE state, when present.
    pub transport: Option<Transport>,
    /// The `sources` element with media sources, when present.
    pub sources: Option<Sources>,
    /// The `force-mute` element, when present.
    pub force_mute: Option<ForceMute>,
    /// The `capability` elements announced by the endpoint.
    pub capabilities: Vec<Capability>,
    /// The `initial-last-n` element, when present.
    pub initial_last_n: Option<InitialLastN>,
}

/// A `media` element: one media kind with its RTP payload types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    /// Media kind (`type` attribute).
    pub media_type: MediaType,
    /// The `payload-type` elements of this media.
    pub payload_types: Vec<PayloadType>,
}

/// A `payload-type` element (`urn:xmpp:jingle:apps:rtp:1`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PayloadType {
    /// Payload name such as `opus` (`name` attribute).
    pub name: Option<String>,
    /// Sample clock rate in Hz (`clockrate` attribute).
    pub clockrate: Option<u32>,
    /// Number of audio channels (`channels` attribute).
    pub channels: Option<u32>,
}

/// A `transport` element: ICE state with an optional SCTP tunnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transport {
    /// Whether this side controls the ICE session (`ice-controlling`).
    pub ice_controlling: Option<bool>,
    /// The `sctp` element, when present.
    pub sctp: Option<Sctp>,
}

/// An empty `sctp` element: announces the SCTP data channel transport.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sctp;

/// The `sources` element: a container of media sources.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sources {
    /// The `media-source` elements.
    pub media_sources: Vec<MediaSource>,
}

/// A `media-source` element: one track with its SSRC list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSource {
    /// Media kind (`type` attribute).
    pub media_type: MediaType,
    /// Source id such as `bd9b6765-v1` (`id` attribute).
    pub id: String,
    /// The `source` elements carrying the SSRCs of this track.
    pub ssrcs: Vec<Ssrc>,
}

/// A `source` element (`urn:xmpp:jingle:apps:rtp:ssma:0`): one SSRC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ssrc {
    /// The synchronization source identifier (`ssrc` attribute).
    pub ssrc: u32,
}

/// A `force-mute` element: the audio and video mute flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForceMute {
    /// Whether audio is force-muted (`audio` attribute).
    pub audio: bool,
    /// Whether video is force-muted (`video` attribute).
    pub video: bool,
}

/// A `capability` element: one announced feature string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capability {
    /// The feature string (`name` attribute).
    pub name: String,
}

/// An `initial-last-n` element: the initial limit on forwarded streams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitialLastN {
    /// The limit (`value` attribute).
    pub value: i32,
}

/// Table of live Colibri2 meetings keyed by meeting id.
///
/// The meeting lifecycle a bridge follows for one room: a `conference-modify`
/// IQ with `create='true'` opens the meeting, the later IQ with
/// `expire='true'` closes it. Applying any other `conference-modify` — no
/// flags, or `create='false'` — does not create a meeting and leaves the
/// table unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MeetingTable {
    meetings: BTreeSet<String>,
}

impl MeetingTable {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Apply one parsed `conference-modify`:
    ///
    /// - `create='true'` without `expire='true'` inserts the meeting id,
    /// - `expire='true'` removes the meeting id,
    /// - anything else does not create a meeting.
    pub fn apply(&mut self, modify: &ConferenceModify) {
        if modify.expire == Some(true) {
            self.meetings.remove(&modify.meeting_id);
        } else if modify.create == Some(true) {
            self.meetings.insert(modify.meeting_id.clone());
        }
    }

    /// Whether the meeting id is currently in the table.
    pub fn contains(&self, meeting_id: &str) -> bool {
        self.meetings.contains(meeting_id)
    }
}

impl ConferenceModifyIq {
    /// Parse a `conference-modify` IQ from its XML wire form.
    pub fn from_xml(xml: &str) -> Result<Self> {
        let mut reader = Reader::from_str(xml);
        reader.config_mut().trim_text(true);
        match reader.read_event()? {
            Event::Start(ref start) if start_name_is(start, "iq") => parse_iq(&mut reader, start),
            _ => Err(Error::Parse(format!(
                "expected the root <iq> element (input ends near byte {})",
                reader.buffer_position()
            ))),
        }
    }

    /// Serialize the IQ to its XML wire form. Byte-compatible with the
    /// reference Java output.
    pub fn to_xml(&self) -> String {
        let mut out = String::new();
        out.push_str("<iq");
        push_attr(&mut out, "xmlns", CLIENT_XMLNS);
        push_attr(&mut out, "id", &self.id);
        push_attr(&mut out, "type", self.iq_type.as_str());
        out.push('>');
        self.payload.write_xml(&mut out);
        out.push_str("</iq>");
        out
    }
}

impl ConferenceModify {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<conference-modify");
        push_attr(out, "xmlns", COLIBRI2_XMLNS);
        push_attr(out, "meeting-id", &self.meeting_id);
        if let Some(name) = &self.name {
            push_attr(out, "name", name);
        }
        if let Some(create) = self.create {
            push_attr(out, "create", bool_str(create));
        }
        if let Some(expire) = self.expire {
            push_attr(out, "expire", bool_str(expire));
        }
        if self.endpoints.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for endpoint in &self.endpoints {
            endpoint.write_xml(out);
        }
        out.push_str("</conference-modify>");
    }
}

impl Endpoint {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<endpoint");
        // The reference (Smack) output re-declares the Colibri2 namespace on
        // every <endpoint>. Kept for byte-compatible serialization.
        push_attr(out, "xmlns", COLIBRI2_XMLNS);
        push_attr(out, "id", &self.id);
        if let Some(stats_id) = &self.stats_id {
            push_attr(out, "stats-id", stats_id);
        }
        let has_children = !self.media.is_empty()
            || self.transport.is_some()
            || self.sources.is_some()
            || self.force_mute.is_some()
            || !self.capabilities.is_empty()
            || self.initial_last_n.is_some();
        if !has_children {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for media in &self.media {
            media.write_xml(out);
        }
        if let Some(transport) = &self.transport {
            transport.write_xml(out);
        }
        if let Some(sources) = &self.sources {
            sources.write_xml(out);
        }
        if let Some(force_mute) = &self.force_mute {
            force_mute.write_xml(out);
        }
        for capability in &self.capabilities {
            capability.write_xml(out);
        }
        if let Some(initial_last_n) = &self.initial_last_n {
            initial_last_n.write_xml(out);
        }
        out.push_str("</endpoint>");
    }
}

impl Media {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<media");
        push_attr(out, "type", self.media_type.as_str());
        if self.payload_types.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for payload_type in &self.payload_types {
            payload_type.write_xml(out);
        }
        out.push_str("</media>");
    }
}

impl PayloadType {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<payload-type");
        push_attr(out, "xmlns", RTP_XMLNS);
        if let Some(name) = &self.name {
            push_attr(out, "name", name);
        }
        if let Some(clockrate) = self.clockrate {
            push_attr(out, "clockrate", &clockrate.to_string());
        }
        if let Some(channels) = self.channels {
            push_attr(out, "channels", &channels.to_string());
        }
        out.push_str("/>");
    }
}

impl Transport {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<transport");
        if let Some(ice_controlling) = self.ice_controlling {
            push_attr(out, "ice-controlling", bool_str(ice_controlling));
        }
        let Some(sctp) = &self.sctp else {
            out.push_str("/>");
            return;
        };
        out.push('>');
        sctp.write_xml(out);
        out.push_str("</transport>");
    }
}

impl Sctp {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<sctp/>");
    }
}

impl Sources {
    fn write_xml(&self, out: &mut String) {
        if self.media_sources.is_empty() {
            out.push_str("<sources/>");
            return;
        }
        out.push_str("<sources>");
        for media_source in &self.media_sources {
            media_source.write_xml(out);
        }
        out.push_str("</sources>");
    }
}

impl MediaSource {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<media-source");
        push_attr(out, "type", self.media_type.as_str());
        push_attr(out, "id", &self.id);
        if self.ssrcs.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for ssrc in &self.ssrcs {
            ssrc.write_xml(out);
        }
        out.push_str("</media-source>");
    }
}

impl Ssrc {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<source");
        push_attr(out, "xmlns", SSMA_XMLNS);
        push_attr(out, "ssrc", &self.ssrc.to_string());
        out.push_str("/>");
    }
}

impl ForceMute {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<force-mute");
        push_attr(out, "audio", bool_str(self.audio));
        push_attr(out, "video", bool_str(self.video));
        out.push_str("/>");
    }
}

impl Capability {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<capability");
        push_attr(out, "name", &self.name);
        out.push_str("/>");
    }
}

impl InitialLastN {
    fn write_xml(&self, out: &mut String) {
        out.push_str("<initial-last-n");
        push_attr(out, "value", &self.value.to_string());
        out.push_str("/>");
    }
}

/// Borrowed slice reader used by the parser.
type XmlReader<'a> = Reader<&'a [u8]>;

fn parse_iq<'a>(
    reader: &mut XmlReader<'a>,
    iq: &BytesStart<'a>,
) -> Result<ConferenceModifyIq> {
    const ELEM: &str = "iq";
    let mut id: Option<String> = None;
    let mut iq_type: Option<IqType> = None;
    for attr in iq.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"xmlns" => require_xmlns(&attr, ELEM, CLIENT_XMLNS)?,
            b"id" => assign_req(&mut id, ELEM, "id", attr_value(&attr)?)?,
            b"type" => assign_req(
                &mut iq_type,
                ELEM,
                "type",
                attr_value(&attr)?.parse::<IqType>()?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    let id = id.ok_or_else(|| missing_attr(ELEM, "id"))?;
    let iq_type = iq_type.ok_or_else(|| missing_attr(ELEM, "type"))?;

    let mut payload: Option<ConferenceModify> = None;
    loop {
        match reader.read_event()? {
            Event::Start(ref child) if start_name_is(child, "conference-modify") => {
                if payload.is_some() {
                    return Err(duplicate_child(ELEM, "conference-modify"));
                }
                payload = Some(parse_conference_modify(reader, child)?);
            }
            Event::Empty(ref child) if start_name_is(child, "conference-modify") => {
                if payload.is_some() {
                    return Err(duplicate_child(ELEM, "conference-modify"));
                }
                payload = Some(conference_modify_attrs(child)?);
            }
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    let payload = payload.ok_or_else(|| {
        Error::Parse(format!("<{ELEM}> carries no <conference-modify> payload"))
    })?;
    Ok(ConferenceModifyIq { id, iq_type, payload })
}

fn parse_conference_modify<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<ConferenceModify> {
    const ELEM: &str = "conference-modify";
    let mut modify = conference_modify_attrs(start)?;
    loop {
        match reader.read_event()? {
            Event::Start(ref child) if start_name_is(child, "endpoint") => {
                modify.endpoints.push(parse_endpoint(reader, child)?);
            }
            Event::Empty(ref child) if start_name_is(child, "endpoint") => {
                modify.endpoints.push(endpoint_attrs(child)?);
            }
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    Ok(modify)
}

fn conference_modify_attrs(start: &BytesStart<'_>) -> Result<ConferenceModify> {
    const ELEM: &str = "conference-modify";
    let mut meeting_id: Option<String> = None;
    let mut name: Option<Option<String>> = None;
    let mut create: Option<Option<bool>> = None;
    let mut expire: Option<Option<bool>> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"xmlns" => require_xmlns(&attr, ELEM, COLIBRI2_XMLNS)?,
            b"meeting-id" => assign_req(&mut meeting_id, ELEM, "meeting-id", attr_value(&attr)?)?,
            b"name" => assign_opt(&mut name, ELEM, "name", attr_value(&attr)?)?,
            b"create" => assign_opt(
                &mut create,
                ELEM,
                "create",
                parse_bool(ELEM, "create", &attr_value(&attr)?)?,
            )?,
            b"expire" => assign_opt(
                &mut expire,
                ELEM,
                "expire",
                parse_bool(ELEM, "expire", &attr_value(&attr)?)?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(ConferenceModify {
        meeting_id: meeting_id.ok_or_else(|| missing_attr(ELEM, "meeting-id"))?,
        name: name.flatten(),
        create: create.flatten(),
        expire: expire.flatten(),
        endpoints: Vec::new(),
    })
}

fn parse_endpoint<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<Endpoint> {
    const ELEM: &str = "endpoint";
    let mut endpoint = endpoint_attrs(start)?;
    loop {
        match reader.read_event()? {
            Event::Start(ref child) => match child.name().as_ref() {
                b"media" => endpoint.media.push(parse_media(reader, child)?),
                b"transport" => {
                    let transport = parse_transport(reader, child)?;
                    set_child_once(&mut endpoint.transport, ELEM, "transport", transport)?;
                }
                b"sources" => {
                    let sources = parse_sources(reader, child)?;
                    set_child_once(&mut endpoint.sources, ELEM, "sources", sources)?;
                }
                b"force-mute" => {
                    let force_mute = parse_force_mute(reader, child)?;
                    set_child_once(&mut endpoint.force_mute, ELEM, "force-mute", force_mute)?;
                }
                b"capability" => endpoint.capabilities.push(parse_capability(reader, child)?),
                b"initial-last-n" => {
                    let initial_last_n = parse_initial_last_n(reader, child)?;
                    set_child_once(&mut endpoint.initial_last_n, ELEM, "initial-last-n", initial_last_n)?;
                }
                other => return Err(unexpected_child(ELEM, &bytes_to_name(other))),
            },
            Event::Empty(ref child) => match child.name().as_ref() {
                b"media" => endpoint.media.push(media_attrs(child)?),
                b"transport" => {
                    let transport = transport_attrs(child)?;
                    set_child_once(&mut endpoint.transport, ELEM, "transport", transport)?;
                }
                b"sources" => set_child_once(&mut endpoint.sources, ELEM, "sources", Sources::default())?,
                b"force-mute" => {
                    let force_mute = force_mute_attrs(child)?;
                    set_child_once(&mut endpoint.force_mute, ELEM, "force-mute", force_mute)?;
                }
                b"capability" => endpoint.capabilities.push(capability_attrs(child)?),
                b"initial-last-n" => {
                    let initial_last_n = initial_last_n_attrs(child)?;
                    set_child_once(&mut endpoint.initial_last_n, ELEM, "initial-last-n", initial_last_n)?;
                }
                other => return Err(unexpected_child(ELEM, &bytes_to_name(other))),
            },
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    Ok(endpoint)
}

fn endpoint_attrs(start: &BytesStart<'_>) -> Result<Endpoint> {
    const ELEM: &str = "endpoint";
    let mut id: Option<String> = None;
    let mut stats_id: Option<Option<String>> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"xmlns" => require_xmlns(&attr, ELEM, COLIBRI2_XMLNS)?,
            b"id" => assign_req(&mut id, ELEM, "id", attr_value(&attr)?)?,
            b"stats-id" => assign_opt(&mut stats_id, ELEM, "stats-id", attr_value(&attr)?)?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(Endpoint {
        id: id.ok_or_else(|| missing_attr(ELEM, "id"))?,
        stats_id: stats_id.flatten(),
        media: Vec::new(),
        transport: None,
        sources: None,
        force_mute: None,
        capabilities: Vec::new(),
        initial_last_n: None,
    })
}

fn parse_media<'a>(reader: &mut XmlReader<'a>, start: &BytesStart<'a>) -> Result<Media> {
    const ELEM: &str = "media";
    let mut media = media_attrs(start)?;
    loop {
        match reader.read_event()? {
            Event::Start(ref child) if start_name_is(child, "payload-type") => {
                media.payload_types.push(parse_payload_type(reader, child)?);
            }
            Event::Empty(ref child) if start_name_is(child, "payload-type") => {
                media.payload_types.push(payload_type_attrs(child)?);
            }
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    Ok(media)
}

fn media_attrs(start: &BytesStart<'_>) -> Result<Media> {
    const ELEM: &str = "media";
    let mut media_type: Option<MediaType> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"type" => assign_req(
                &mut media_type,
                ELEM,
                "type",
                attr_value(&attr)?.parse::<MediaType>()?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(Media {
        media_type: media_type.ok_or_else(|| missing_attr(ELEM, "type"))?,
        payload_types: Vec::new(),
    })
}

fn parse_payload_type<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<PayloadType> {
    const ELEM: &str = "payload-type";
    let payload_type = payload_type_attrs(start)?;
    expect_empty_body(reader, ELEM)?;
    Ok(payload_type)
}

fn payload_type_attrs(start: &BytesStart<'_>) -> Result<PayloadType> {
    const ELEM: &str = "payload-type";
    let mut name: Option<Option<String>> = None;
    let mut clockrate: Option<Option<u32>> = None;
    let mut channels: Option<Option<u32>> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"xmlns" => require_xmlns(&attr, ELEM, RTP_XMLNS)?,
            b"name" => assign_opt(&mut name, ELEM, "name", attr_value(&attr)?)?,
            b"clockrate" => assign_opt(
                &mut clockrate,
                ELEM,
                "clockrate",
                parse_number(ELEM, "clockrate", &attr_value(&attr)?)?,
            )?,
            b"channels" => assign_opt(
                &mut channels,
                ELEM,
                "channels",
                parse_number(ELEM, "channels", &attr_value(&attr)?)?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(PayloadType {
        name: name.flatten(),
        clockrate: clockrate.flatten(),
        channels: channels.flatten(),
    })
}

fn parse_transport<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<Transport> {
    const ELEM: &str = "transport";
    let mut transport = transport_attrs(start)?;
    loop {
        match reader.read_event()? {
            Event::Start(ref child) if start_name_is(child, "sctp") => {
                sctp_attrs(child)?;
                expect_empty_body(reader, "sctp")?;
                set_child_once(&mut transport.sctp, ELEM, "sctp", Sctp)?;
            }
            Event::Empty(ref child) if start_name_is(child, "sctp") => {
                sctp_attrs(child)?;
                set_child_once(&mut transport.sctp, ELEM, "sctp", Sctp)?;
            }
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    Ok(transport)
}

fn transport_attrs(start: &BytesStart<'_>) -> Result<Transport> {
    const ELEM: &str = "transport";
    let mut ice_controlling: Option<Option<bool>> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"ice-controlling" => assign_opt(
                &mut ice_controlling,
                ELEM,
                "ice-controlling",
                parse_bool(ELEM, "ice-controlling", &attr_value(&attr)?)?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(Transport {
        ice_controlling: ice_controlling.flatten(),
        sctp: None,
    })
}

fn sctp_attrs(start: &BytesStart<'_>) -> Result<Sctp> {
    const ELEM: &str = "sctp";
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        return Err(unexpected_attr(ELEM, &key_string(&attr)));
    }
    Ok(Sctp)
}

fn parse_sources<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<Sources> {
    const ELEM: &str = "sources";
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        return Err(unexpected_attr(ELEM, &key_string(&attr)));
    }
    let mut sources = Sources::default();
    loop {
        match reader.read_event()? {
            Event::Start(ref child) if start_name_is(child, "media-source") => {
                sources.media_sources.push(parse_media_source(reader, child)?);
            }
            Event::Empty(ref child) if start_name_is(child, "media-source") => {
                sources.media_sources.push(media_source_attrs(child)?);
            }
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    Ok(sources)
}

fn parse_media_source<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<MediaSource> {
    const ELEM: &str = "media-source";
    let mut media_source = media_source_attrs(start)?;
    loop {
        match reader.read_event()? {
            Event::Start(ref child) if start_name_is(child, "source") => {
                let ssrc = ssrc_attrs(child)?;
                expect_empty_body(reader, "source")?;
                media_source.ssrcs.push(ssrc);
            }
            Event::Empty(ref child) if start_name_is(child, "source") => {
                media_source.ssrcs.push(ssrc_attrs(child)?);
            }
            Event::End(ref end) if end_name_is(end, ELEM) => break,
            Event::Eof => return Err(unexpected_eof(ELEM)),
            _ => return Err(unexpected_content(ELEM, reader.buffer_position())),
        }
    }
    Ok(media_source)
}

fn media_source_attrs(start: &BytesStart<'_>) -> Result<MediaSource> {
    const ELEM: &str = "media-source";
    let mut media_type: Option<MediaType> = None;
    let mut id: Option<String> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"type" => assign_req(
                &mut media_type,
                ELEM,
                "type",
                attr_value(&attr)?.parse::<MediaType>()?,
            )?,
            b"id" => assign_req(&mut id, ELEM, "id", attr_value(&attr)?)?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(MediaSource {
        media_type: media_type.ok_or_else(|| missing_attr(ELEM, "type"))?,
        id: id.ok_or_else(|| missing_attr(ELEM, "id"))?,
        ssrcs: Vec::new(),
    })
}

fn ssrc_attrs(start: &BytesStart<'_>) -> Result<Ssrc> {
    const ELEM: &str = "source";
    let mut ssrc: Option<u32> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"xmlns" => require_xmlns(&attr, ELEM, SSMA_XMLNS)?,
            b"ssrc" => assign_req(
                &mut ssrc,
                ELEM,
                "ssrc",
                parse_number(ELEM, "ssrc", &attr_value(&attr)?)?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(Ssrc {
        ssrc: ssrc.ok_or_else(|| missing_attr(ELEM, "ssrc"))?,
    })
}

fn parse_force_mute<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<ForceMute> {
    const ELEM: &str = "force-mute";
    let force_mute = force_mute_attrs(start)?;
    expect_empty_body(reader, ELEM)?;
    Ok(force_mute)
}

fn force_mute_attrs(start: &BytesStart<'_>) -> Result<ForceMute> {
    const ELEM: &str = "force-mute";
    let mut audio: Option<bool> = None;
    let mut video: Option<bool> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"audio" => assign_req(
                &mut audio,
                ELEM,
                "audio",
                parse_bool(ELEM, "audio", &attr_value(&attr)?)?,
            )?,
            b"video" => assign_req(
                &mut video,
                ELEM,
                "video",
                parse_bool(ELEM, "video", &attr_value(&attr)?)?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(ForceMute {
        audio: audio.ok_or_else(|| missing_attr(ELEM, "audio"))?,
        video: video.ok_or_else(|| missing_attr(ELEM, "video"))?,
    })
}

fn parse_capability<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<Capability> {
    const ELEM: &str = "capability";
    let capability = capability_attrs(start)?;
    expect_empty_body(reader, ELEM)?;
    Ok(capability)
}

fn capability_attrs(start: &BytesStart<'_>) -> Result<Capability> {
    const ELEM: &str = "capability";
    let mut name: Option<String> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"name" => assign_req(&mut name, ELEM, "name", attr_value(&attr)?)?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(Capability {
        name: name.ok_or_else(|| missing_attr(ELEM, "name"))?,
    })
}

fn parse_initial_last_n<'a>(
    reader: &mut XmlReader<'a>,
    start: &BytesStart<'a>,
) -> Result<InitialLastN> {
    const ELEM: &str = "initial-last-n";
    let initial_last_n = initial_last_n_attrs(start)?;
    expect_empty_body(reader, ELEM)?;
    Ok(initial_last_n)
}

fn initial_last_n_attrs(start: &BytesStart<'_>) -> Result<InitialLastN> {
    const ELEM: &str = "initial-last-n";
    let mut value: Option<i32> = None;
    for attr in start.attributes() {
        let attr = attr.map_err(quick_xml::Error::from)?;
        match attr.key.as_ref() {
            b"value" => assign_req(
                &mut value,
                ELEM,
                "value",
                parse_number(ELEM, "value", &attr_value(&attr)?)?,
            )?,
            _ => return Err(unexpected_attr(ELEM, &key_string(&attr))),
        }
    }
    Ok(InitialLastN {
        value: value.ok_or_else(|| missing_attr(ELEM, "value"))?,
    })
}

// ---------------------------------------------------------------------------
// Parsing helpers
// ---------------------------------------------------------------------------

/// Compare a start or empty tag name against a literal name.
fn start_name_is(start: &BytesStart<'_>, want: &str) -> bool {
    start.name().as_ref() == want.as_bytes()
}

/// Compare an end tag name against a literal name.
fn end_name_is(end: &BytesEnd<'_>, want: &str) -> bool {
    end.name().as_ref() == want.as_bytes()
}

/// Decode and normalize an attribute value into an owned string.
fn attr_value(attr: &Attribute<'_>) -> Result<String> {
    attr.normalized_value(XmlVersion::Implicit1_0)
        .map(|value| value.into_owned())
        .map_err(Error::Xml)
}

/// Render an attribute name as a string for error messages.
fn key_string(attr: &Attribute<'_>) -> String {
    String::from_utf8_lossy(attr.key.as_ref()).into_owned()
}

/// Render an element name as a string for error messages.
fn bytes_to_name(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Check a `xmlns` attribute against the namespace the element requires.
fn require_xmlns(attr: &Attribute<'_>, elem: &str, want: &str) -> Result<()> {
    let found = attr_value(attr)?;
    if found != want {
        return Err(Error::Parse(format!(
            "<{elem}> declares xmlns='{found}' where '{want}' is required"
        )));
    }
    Ok(())
}

/// Store a required attribute, rejecting duplicates.
fn assign_req<T>(slot: &mut Option<T>, elem: &str, name: &str, value: T) -> Result<()> {
    if slot.replace(value).is_some() {
        return Err(duplicate_attr(elem, name));
    }
    Ok(())
}

/// Store an optional attribute, rejecting duplicates.
fn assign_opt<T>(slot: &mut Option<Option<T>>, elem: &str, name: &str, value: T) -> Result<()> {
    if slot.replace(Some(value)).is_some() {
        return Err(duplicate_attr(elem, name));
    }
    Ok(())
}

/// Store a singleton child element, rejecting duplicates.
fn set_child_once<T>(slot: &mut Option<T>, elem: &str, name: &str, value: T) -> Result<()> {
    if slot.is_some() {
        return Err(duplicate_child(elem, name));
    }
    *slot = Some(value);
    Ok(())
}

/// Parse an XML boolean attribute value (`true`, `false`, `1`, `0`).
fn parse_bool(elem: &str, name: &str, value: &str) -> Result<bool> {
    match value {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(Error::Parse(format!(
            "attribute '{name}' on <{elem}> has invalid boolean value '{value}'"
        ))),
    }
}

/// Parse a numeric attribute value.
fn parse_number<T>(elem: &str, name: &str, value: &str) -> Result<T>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    value.parse::<T>().map_err(|source| {
        Error::Parse(format!(
            "attribute '{name}' on <{elem}> is not a valid number: {source}"
        ))
    })
}

/// Consume the body of an element that must have no children and no text.
fn expect_empty_body<'a>(reader: &mut XmlReader<'a>, elem: &str) -> Result<()> {
    match reader.read_event()? {
        Event::End(ref end) if end_name_is(end, elem) => Ok(()),
        Event::Eof => Err(unexpected_eof(elem)),
        _ => Err(unexpected_content(elem, reader.buffer_position())),
    }
}

fn duplicate_attr(elem: &str, name: &str) -> Error {
    Error::Parse(format!("duplicate attribute '{name}' on <{elem}>"))
}

fn duplicate_child(elem: &str, name: &str) -> Error {
    Error::Parse(format!("duplicate element <{name}> in <{elem}>"))
}

fn missing_attr(elem: &str, name: &str) -> Error {
    Error::Parse(format!("<{elem}> is missing the required attribute '{name}'"))
}

fn unexpected_attr(elem: &str, name: &str) -> Error {
    Error::Parse(format!("unexpected attribute '{name}' on <{elem}>"))
}

fn unexpected_child(elem: &str, name: &str) -> Error {
    Error::Parse(format!("unexpected child element <{name}> in <{elem}>"))
}

fn unexpected_content(elem: &str, position: u64) -> Error {
    Error::Parse(format!("unexpected content inside <{elem}> at byte {position}"))
}

fn unexpected_eof(elem: &str) -> Error {
    Error::Parse(format!("<{elem}> ends before its closing tag (unexpected EOF)"))
}

// ---------------------------------------------------------------------------
// Serialization helpers
// ---------------------------------------------------------------------------

/// Append one single-quoted attribute to the output.
fn push_attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("='");
    out.push_str(&escape(value));
    out.push('\'');
}

/// Wire form of a boolean attribute value.
fn bool_str(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}
