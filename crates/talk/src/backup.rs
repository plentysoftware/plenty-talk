//! The backup's parts, as 0.20.4 writes and reads them (`TalkBackup.writeTo`, `TalkData`): a .zip with
//! `contacts.vcf` (see [`crate::vcard`]), `calls.json` and `texts.json`, locked when a password is set.
//!
//! - `calls.json`: kotlinx's `Json.encodeToString(List<RecentCall>)` (defaults left out): each call's `id`,
//!   `phoneNumber`, `name`, `photoUri`, `startTS`, `duration`, `type`, `simID`, `simColor`, `specificNumber`,
//!   `specificType`, `isUnknownNumber`, and `groupedCalls` (the same, nested) when the call stands for several.
//! - `texts.json`: kotlinx with defaults (`Json { encodeDefaults = true }`), a list of SMS and MMS in Fossify's
//!   `SmsBackup` and `MmsBackup` shapes, each ending `"backupType": "sms"` or `"mms"`; an MMS part's `data` is
//!   Android's `Base64.DEFAULT` (lines of 76 with `\n`). Older Fossify files (and other apps') use the column names
//!   (`sub_id`, `date_sent`, `m_type`, `ct`…), which are read too.

use base64::Engine;
use serde_json::{json, Map, Value};

use crate::records::Call;

/// The backup's file names.
pub const CONTACTS_FILE: &str = "contacts.vcf";
/// Calls.
pub const CALLS_FILE: &str = "calls.json";
/// Texts.
pub const TEXTS_FILE: &str = "texts.json";
/// The most one part may be (a bigger one isn't a Talk backup).
pub const MAX_PART: u64 = 256 * 1024 * 1024;

/// A backup file's name: `plenty-<app>-yyyy-MM-dd-HHmm.zip`.
pub fn file_name(app_id: &str, stamp: &str) -> String {
    format!("plenty-{app_id}-{stamp}.zip")
}

/// What's wrong with a file brought in, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BadFile {
    /// Not a list of calls or texts.
    NotOurs,
}

fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn i(v: &Value, k: &str) -> i64 {
    match v.get(k) {
        Some(Value::Number(n)) => n
            .as_i64()
            .or_else(|| n.as_f64().map(|f| f as i64))
            .unwrap_or(0),
        Some(Value::String(x)) => x.trim().parse().unwrap_or(0),
        Some(Value::Bool(b)) => i64::from(*b),
        _ => 0,
    }
}

/// One call in `calls.json`, with what the Kotlin kept for showing it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecentCall {
    /// The call log's id.
    pub id: i64,
    /// The number.
    pub phone_number: String,
    /// The name.
    pub name: String,
    /// The photo's address.
    pub photo_uri: String,
    /// The start (ms).
    pub start: i64,
    /// Seconds.
    pub duration: i64,
    /// Android's call type.
    pub kind: i64,
    /// The SIM's number in the list (1, 2), or -1.
    pub sim_id: i64,
    /// The SIM's colour.
    pub sim_color: i64,
    /// The number the call was to, for a contact with several.
    pub specific_number: String,
    /// That number's kind.
    pub specific_type: String,
    /// Not a contact.
    pub unknown: bool,
}

impl RecentCall {
    /// As a call to put in the call log.
    pub fn to_call(&self) -> Call {
        Call {
            id: self.id.to_string(),
            number: self.phone_number.clone(),
            name: self.name.clone(),
            kind: self.kind,
            start: self.start,
            duration: self.duration,
            sim: String::new(),
        }
    }

    fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), json!(self.id));
        m.insert("phoneNumber".into(), json!(self.phone_number));
        m.insert("name".into(), json!(self.name));
        m.insert("photoUri".into(), json!(self.photo_uri));
        m.insert("startTS".into(), json!(self.start));
        m.insert("duration".into(), json!(self.duration));
        m.insert("type".into(), json!(self.kind));
        m.insert("simID".into(), json!(self.sim_id));
        m.insert("simColor".into(), json!(self.sim_color));
        m.insert("specificNumber".into(), json!(self.specific_number));
        m.insert("specificType".into(), json!(self.specific_type));
        m.insert("isUnknownNumber".into(), json!(self.unknown));
        Value::Object(m)
    }

    fn from_json(v: &Value) -> RecentCall {
        RecentCall {
            id: i(v, "id"),
            phone_number: s(v, "phoneNumber"),
            name: s(v, "name"),
            photo_uri: s(v, "photoUri"),
            start: i(v, "startTS"),
            duration: i(v, "duration"),
            kind: i(v, "type"),
            sim_id: i(v, "simID"),
            sim_color: i(v, "simColor"),
            specific_number: s(v, "specificNumber"),
            specific_type: s(v, "specificType"),
            unknown: v
                .get("isUnknownNumber")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }
    }
}

/// `calls.json` as 0.20.4 writes it (flat: every call its own entry).
pub fn write_calls(calls: &[RecentCall]) -> String {
    Value::Array(calls.iter().map(RecentCall::to_json).collect()).to_string()
}

/// Reads `calls.json`: every call, grouped ones too, each once (by start and number), newest first.
pub fn read_calls(text: &str) -> Result<Vec<RecentCall>, BadFile> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}'))
    else {
        return Err(BadFile::NotOurs);
    };
    let mut out: Vec<RecentCall> = Vec::new();
    let mut add = |v: &Value| {
        if v.get("startTS").is_none() {
            return;
        }
        let c = RecentCall::from_json(v);
        if !out
            .iter()
            .any(|o| o.start == c.start && o.phone_number == c.phone_number)
        {
            out.push(c);
        }
    };
    for v in &list {
        add(v);
        if let Some(Value::Array(g)) = v.get("groupedCalls") {
            for x in g {
                add(x);
            }
        }
    }
    if out.is_empty() && !list.is_empty() {
        return Err(BadFile::NotOurs);
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.start));
    Ok(out)
}

/// An MMS address.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MmsAddress {
    /// The number.
    pub address: String,
    /// 137 from, 151 to, 130 cc.
    pub kind: i64,
    /// Character set (106 is UTF-8).
    pub charset: i64,
}

/// An MMS part.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MmsPart {
    /// `cd`.
    pub content_disposition: Option<String>,
    /// `chset`.
    pub charset: Option<String>,
    /// `cid`.
    pub content_id: Option<String>,
    /// `cl`.
    pub content_location: Option<String>,
    /// `ct`.
    pub content_type: String,
    /// `ctt_s`.
    pub ct_start: Option<String>,
    /// `ctt_t`.
    pub ct_type: Option<String>,
    /// `fn`.
    pub filename: Option<String>,
    /// `name`.
    pub name: Option<String>,
    /// `seq`.
    pub seq: i64,
    /// The words of a text part.
    pub text: Option<String>,
    /// A picture's or file's bytes.
    pub data: Option<Vec<u8>>,
}

/// A text in `texts.json`.
#[derive(Debug, Clone, PartialEq)]
pub enum Backed {
    /// An SMS (`SmsBackup`).
    Sms {
        /// `subscriptionId`.
        sub_id: i64,
        /// `address`.
        address: String,
        /// `body`.
        body: Option<String>,
        /// `date`.
        date: i64,
        /// `dateSent`.
        date_sent: i64,
        /// `locked`.
        locked: i64,
        /// `protocol`.
        protocol: Option<String>,
        /// `read`.
        read: i64,
        /// `status`.
        status: i64,
        /// `type`.
        kind: i64,
        /// `serviceCenter`.
        service_center: Option<String>,
    },
    /// An MMS (`MmsBackup`).
    Mms(Box<Mms>),
}

/// An MMS in `texts.json`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mms {
    /// `creator`.
    pub creator: Option<String>,
    /// `contentType`.
    pub content_type: Option<String>,
    /// `deliveryReport`.
    pub delivery_report: i64,
    /// `date` (seconds, as Android's MMS store).
    pub date: i64,
    /// `dateSent`.
    pub date_sent: i64,
    /// `locked`.
    pub locked: i64,
    /// `messageType`.
    pub message_type: i64,
    /// `messageBox`.
    pub message_box: i64,
    /// `read`.
    pub read: i64,
    /// `readReport`.
    pub read_report: i64,
    /// `seen`.
    pub seen: i64,
    /// `textOnly`.
    pub text_only: i64,
    /// `status`.
    pub status: Option<String>,
    /// `subject`.
    pub subject: Option<String>,
    /// `subjectCharSet`.
    pub subject_charset: Option<String>,
    /// `subscriptionId`.
    pub sub_id: i64,
    /// `transactionId`.
    pub transaction_id: Option<String>,
    /// `addresses`.
    pub addresses: Vec<MmsAddress>,
    /// `parts`.
    pub parts: Vec<MmsPart>,
}

fn opt(v: &Value, k: &str, old: &str) -> Option<String> {
    match v.get(k).or_else(|| v.get(old)) {
        Some(Value::String(x)) => Some(x.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

fn num(v: &Value, k: &str, old: &str) -> i64 {
    if v.get(k).is_some() {
        i(v, k)
    } else {
        i(v, old)
    }
}

fn o(x: &Option<String>) -> Value {
    x.as_ref().map(|s| json!(s)).unwrap_or(Value::Null)
}

/// Android's `Base64.DEFAULT`: standard, padded, a line break after every 76 characters and at the end.
pub fn base64_android(bytes: &[u8]) -> String {
    let plain = base64::engine::general_purpose::STANDARD.encode(bytes);
    let mut out = String::with_capacity(plain.len() + plain.len() / 76 + 1);
    let chars: Vec<char> = plain.chars().collect();
    for chunk in chars.chunks(76) {
        out.extend(chunk.iter());
        out.push('\n');
    }
    out
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    base64::engine::general_purpose::STANDARD.decode(clean).ok()
}

impl Backed {
    fn to_json(&self) -> Value {
        let mut m = Map::new();
        match self {
            Backed::Sms {
                sub_id,
                address,
                body,
                date,
                date_sent,
                locked,
                protocol,
                read,
                status,
                kind,
                service_center,
            } => {
                m.insert("subscriptionId".into(), json!(sub_id));
                m.insert("address".into(), json!(address));
                m.insert("body".into(), o(body));
                m.insert("date".into(), json!(date));
                m.insert("dateSent".into(), json!(date_sent));
                m.insert("locked".into(), json!(locked));
                m.insert("protocol".into(), o(protocol));
                m.insert("read".into(), json!(read));
                m.insert("status".into(), json!(status));
                m.insert("type".into(), json!(kind));
                m.insert("serviceCenter".into(), o(service_center));
                m.insert("backupType".into(), json!("sms"));
            }
            Backed::Mms(x) => {
                m.insert("creator".into(), o(&x.creator));
                m.insert("contentType".into(), o(&x.content_type));
                m.insert("deliveryReport".into(), json!(x.delivery_report));
                m.insert("date".into(), json!(x.date));
                m.insert("dateSent".into(), json!(x.date_sent));
                m.insert("locked".into(), json!(x.locked));
                m.insert("messageType".into(), json!(x.message_type));
                m.insert("messageBox".into(), json!(x.message_box));
                m.insert("read".into(), json!(x.read));
                m.insert("readReport".into(), json!(x.read_report));
                m.insert("seen".into(), json!(x.seen));
                m.insert("textOnly".into(), json!(x.text_only));
                m.insert("status".into(), o(&x.status));
                m.insert("subject".into(), o(&x.subject));
                m.insert("subjectCharSet".into(), o(&x.subject_charset));
                m.insert("subscriptionId".into(), json!(x.sub_id));
                m.insert("transactionId".into(), o(&x.transaction_id));
                m.insert(
                    "addresses".into(),
                    Value::Array(
                        x.addresses
                            .iter()
                            .map(|a| json!({"address": a.address, "type": a.kind, "charset": a.charset}))
                            .collect(),
                    ),
                );
                m.insert(
                    "parts".into(),
                    Value::Array(
                        x.parts
                            .iter()
                            .map(|p| {
                                let mut pm = Map::new();
                                pm.insert("contentDisposition".into(), o(&p.content_disposition));
                                pm.insert("charset".into(), o(&p.charset));
                                pm.insert("contentId".into(), o(&p.content_id));
                                pm.insert("contentLocation".into(), o(&p.content_location));
                                pm.insert("contentType".into(), json!(p.content_type));
                                pm.insert("ctStart".into(), o(&p.ct_start));
                                pm.insert("ctType".into(), o(&p.ct_type));
                                pm.insert("filename".into(), o(&p.filename));
                                pm.insert("name".into(), o(&p.name));
                                pm.insert("sequenceOrder".into(), json!(p.seq));
                                pm.insert("text".into(), o(&p.text));
                                pm.insert(
                                    "data".into(),
                                    p.data
                                        .as_ref()
                                        .map(|d| json!(base64_android(d)))
                                        .unwrap_or(Value::Null),
                                );
                                Value::Object(pm)
                            })
                            .collect(),
                    ),
                );
                m.insert("backupType".into(), json!("mms"));
            }
        }
        Value::Object(m)
    }

    fn from_json(v: &Value) -> Option<Backed> {
        let kind = v.get("backupType").and_then(Value::as_str);
        let is_mms = match kind {
            Some("mms") => true,
            Some("sms") => false,
            // older files without the kind: an MMS has parts
            _ => v.get("parts").is_some(),
        };
        if !is_mms {
            let address = opt(v, "address", "address")?;
            return Some(Backed::Sms {
                sub_id: num(v, "subscriptionId", "sub_id"),
                address,
                body: opt(v, "body", "body"),
                date: num(v, "date", "date"),
                date_sent: num(v, "dateSent", "date_sent"),
                locked: num(v, "locked", "locked"),
                protocol: opt(v, "protocol", "protocol"),
                read: num(v, "read", "read"),
                status: num(v, "status", "status"),
                kind: num(v, "type", "type"),
                service_center: opt(v, "serviceCenter", "service_center"),
            });
        }
        let addresses = v
            .get("addresses")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|x| MmsAddress {
                        address: s(x, "address"),
                        kind: i(x, "type"),
                        charset: i(x, "charset"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let parts = v
            .get("parts")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|p| MmsPart {
                        content_disposition: opt(p, "contentDisposition", "cd"),
                        charset: opt(p, "charset", "chset"),
                        content_id: opt(p, "contentId", "cid"),
                        content_location: opt(p, "contentLocation", "cl"),
                        content_type: opt(p, "contentType", "ct").unwrap_or_default(),
                        ct_start: opt(p, "ctStart", "ctt_s"),
                        ct_type: opt(p, "ctType", "ctt_t"),
                        filename: opt(p, "filename", "fn"),
                        name: opt(p, "name", "name"),
                        seq: num(p, "sequenceOrder", "seq"),
                        text: opt(p, "text", "text"),
                        data: opt(p, "data", "data").and_then(|d| unbase64(&d)),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Backed::Mms(Box::new(Mms {
            creator: opt(v, "creator", "creator"),
            content_type: opt(v, "contentType", "ct_t"),
            delivery_report: num(v, "deliveryReport", "d_rpt"),
            date: num(v, "date", "date"),
            date_sent: num(v, "dateSent", "date_sent"),
            locked: num(v, "locked", "locked"),
            message_type: num(v, "messageType", "m_type"),
            message_box: num(v, "messageBox", "msg_box"),
            read: num(v, "read", "read"),
            read_report: num(v, "readReport", "rr"),
            seen: num(v, "seen", "seen"),
            text_only: num(v, "textOnly", "text_only"),
            status: opt(v, "status", "st"),
            subject: opt(v, "subject", "sub"),
            subject_charset: opt(v, "subjectCharSet", "sub_cs"),
            sub_id: num(v, "subscriptionId", "sub_id"),
            transaction_id: opt(v, "transactionId", "tr_id"),
            addresses,
            parts,
        })))
    }
}

/// `texts.json` as 0.20.4 writes it.
pub fn write_texts(texts: &[Backed]) -> String {
    Value::Array(texts.iter().map(Backed::to_json).collect()).to_string()
}

/// Reads `texts.json` (0.20.4's names or the older column names). Entries that aren't texts are left out.
pub fn read_texts(text: &str) -> Result<Vec<Backed>, BadFile> {
    let Ok(Value::Array(list)) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}'))
    else {
        return Err(BadFile::NotOurs);
    };
    let out: Vec<Backed> = list.iter().filter_map(Backed::from_json).collect();
    if out.is_empty() && !list.is_empty() {
        return Err(BadFile::NotOurs);
    }
    Ok(out)
}

/// Which part a file brought in on its own is (`TalkData.bring`): a vCard, calls (by its name) or texts.
pub fn kind_of_single(head: &str, name: Option<&str>) -> Option<&'static str> {
    let t = head.trim_start_matches(['\u{feff}', ' ', '\n', '\r', '\t']);
    if t.starts_with("BEGIN:VCARD") {
        Some(CONTACTS_FILE)
    } else if name.is_some_and(|n| n.to_lowercase().contains("call")) {
        Some(CALLS_FILE)
    } else if t.starts_with('[') || t.starts_with('<') {
        Some(TEXTS_FILE)
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    // what kotlinx writes for a RecentCall (no groupedCalls, no dayCode: both left out as defaults)
    const CALLS: &str = r#"[{"id":12,"phoneNumber":"0400 111 222","name":"Sam","photoUri":"","startTS":1765000000000,"duration":63,"type":1,"simID":1,"simColor":-16776961,"specificNumber":"","specificType":"","isUnknownNumber":false}]"#;

    #[test]
    fn calls_json_both_ways() {
        let calls = read_calls(CALLS).unwrap_or_default();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].duration, 63);
        assert_eq!(write_calls(&calls), CALLS);
        assert_eq!(calls[0].to_call().kind, 1);
    }

    #[test]
    fn grouped_calls_come_in_once_each() {
        let grouped = r#"[{"id":3,"phoneNumber":"1","name":"","photoUri":"","startTS":300,"duration":0,"type":3,"simID":-1,"simColor":0,"specificNumber":"","specificType":"","isUnknownNumber":true,
            "groupedCalls":[{"id":3,"phoneNumber":"1","name":"","photoUri":"","startTS":300,"duration":0,"type":3,"simID":-1,"simColor":0,"specificNumber":"","specificType":"","isUnknownNumber":true},
                            {"id":2,"phoneNumber":"1","name":"","photoUri":"","startTS":200,"duration":0,"type":3,"simID":-1,"simColor":0,"specificNumber":"","specificType":"","isUnknownNumber":true}]}]"#;
        let c = read_calls(grouped).unwrap_or_default();
        assert_eq!(
            c.iter().map(|x| x.start).collect::<Vec<_>>(),
            vec![300, 200]
        );
        assert_eq!(read_calls("{}"), Err(BadFile::NotOurs));
        assert_eq!(read_calls(r#"[{"x":1}]"#), Err(BadFile::NotOurs));
        assert_eq!(read_calls("[]"), Ok(Vec::new()));
    }

    // what kotlinx writes for an SmsBackup and an MmsBackup with encodeDefaults = true
    const TEXTS: &str = r#"[{"subscriptionId":1,"address":"0400 111 222","body":"See you at 6","date":1765000000000,"dateSent":1764999999000,"locked":0,"protocol":"0","read":1,"status":-1,"type":1,"serviceCenter":null,"backupType":"sms"},{"creator":"org.plentysoftware.talk","contentType":"application/vnd.wap.multipart.related","deliveryReport":128,"date":1765000000,"dateSent":0,"locked":0,"messageType":128,"messageBox":2,"read":1,"readReport":128,"seen":1,"textOnly":0,"status":null,"subject":null,"subjectCharSet":null,"subscriptionId":1,"transactionId":"T1","addresses":[{"address":"0400111222","type":151,"charset":106}],"parts":[{"contentDisposition":null,"charset":"106","contentId":"<text_0>","contentLocation":"text_0.txt","contentType":"text/plain","ctStart":null,"ctType":null,"filename":null,"name":null,"sequenceOrder":0,"text":"Look!","data":null},{"contentDisposition":null,"charset":null,"contentId":"<img>","contentLocation":"img.jpg","contentType":"image/jpeg","ctStart":null,"ctType":null,"filename":null,"name":"img.jpg","sequenceOrder":0,"text":null,"data":"/9j/4AAQ\n"}],"backupType":"mms"}]"#;

    #[test]
    fn texts_json_both_ways() {
        let t = read_texts(TEXTS).unwrap_or_default();
        assert_eq!(t.len(), 2);
        assert_eq!(write_texts(&t), TEXTS);
        match &t[1] {
            Backed::Mms(m) => {
                assert_eq!(
                    m.parts[1].data.as_deref(),
                    Some(&[0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10][..])
                );
                assert_eq!(m.addresses[0].kind, 151);
            }
            Backed::Sms { .. } => unreachable!(),
        }
    }

    #[test]
    fn older_column_names_come_in() {
        let old = r#"[{"sub_id":1,"address":"0400","body":"hi","date":5,"date_sent":4,"locked":0,"protocol":null,"read":1,"status":-1,"type":2,"service_center":null},{"x":1}]"#;
        let t = read_texts(old).unwrap_or_default();
        assert_eq!(t.len(), 1);
        match &t[0] {
            Backed::Sms {
                kind, date_sent, ..
            } => assert_eq!((*kind, *date_sent), (2, 4)),
            Backed::Mms(_) => unreachable!(),
        }
        assert_eq!(read_texts("nope"), Err(BadFile::NotOurs));
    }

    #[test]
    fn android_base64_breaks_lines() {
        let b = base64_android(&[0u8; 60]);
        let lines: Vec<&str> = b.split('\n').collect();
        assert_eq!(lines[0].len(), 76);
        assert!(b.ends_with('\n'));
        assert_eq!(unbase64(&b), Some(vec![0u8; 60]));
    }

    #[test]
    fn a_single_file_is_known_by_its_start() {
        assert_eq!(
            kind_of_single("\u{feff}BEGIN:VCARD", None),
            Some(CONTACTS_FILE)
        );
        assert_eq!(
            kind_of_single("[{", Some("calls-2026.json")),
            Some(CALLS_FILE)
        );
        assert_eq!(kind_of_single("[{", Some("x.json")), Some(TEXTS_FILE));
        assert_eq!(kind_of_single("<smses>", None), Some(TEXTS_FILE));
        assert_eq!(kind_of_single("hello", None), None);
        assert_eq!(
            file_name("talk", "2026-12-16-0930"),
            "plenty-talk-2026-12-16-0930.zip"
        );
    }
}
