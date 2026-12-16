//! Picture messages' bytes (facts only: the OMA MMS encapsulation 1.2 and WAP's WSP encoding): the notice a carrier
//! pushes (`m-notification-ind`), the message fetched (`m-retrieve-conf`) and its parts, the message to send
//! (`m-send-req`) and the "got it" answer (`m-notifyresp-ind`). Outside bytes never crash: a broken PDU is `None`.

/// A part of a picture message.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Part {
    /// Its type (`image/jpeg`, `text/plain`…).
    pub content_type: String,
    /// Its name, if it has one.
    pub name: String,
    /// Its bytes.
    pub data: Vec<u8>,
}

impl Part {
    /// A text part's words.
    pub fn text(&self) -> Option<String> {
        self.content_type
            .starts_with("text/plain")
            .then(|| String::from_utf8_lossy(&self.data).to_string())
    }

    /// Whether it's a picture.
    pub fn is_picture(&self) -> bool {
        self.content_type.starts_with("image/")
    }
}

/// What a PDU's headers say (only what the four apps use).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Pdu {
    /// The message type (`0x82` notice, `0x84` fetched, `0x80` to send…).
    pub message_type: u8,
    /// The transaction's id.
    pub transaction: String,
    /// Where to fetch it (a notice).
    pub location: String,
    /// Who sent it.
    pub from: String,
    /// Who it's to.
    pub to: Vec<String>,
    /// Its subject.
    pub subject: String,
    /// When (seconds since 1970).
    pub date: i64,
    /// Its size (a notice).
    pub size: i64,
    /// The parts (a fetched message).
    pub parts: Vec<Part>,
}

/// Message types.
pub mod kind {
    /// To send.
    pub const SEND_REQ: u8 = 0x80;
    /// A carrier's notice.
    pub const NOTIFICATION_IND: u8 = 0x82;
    /// The answer to a notice.
    pub const NOTIFYRESP_IND: u8 = 0x83;
    /// A fetched message.
    pub const RETRIEVE_CONF: u8 = 0x84;
}

const WELL_KNOWN: [(u8, &str); 14] = [
    (0x00, "*/*"),
    (0x01, "text/*"),
    (0x02, "text/html"),
    (0x03, "text/plain"),
    (0x06, "text/x-vcalendar"),
    (0x07, "text/x-vcard"),
    (0x1C, "image/*"),
    (0x1D, "image/gif"),
    (0x1E, "image/jpeg"),
    (0x1F, "image/tiff"),
    (0x20, "image/png"),
    (0x21, "image/vnd.wap.wbmp"),
    (0x23, "application/vnd.wap.multipart.mixed"),
    (0x33, "application/vnd.wap.multipart.related"),
];

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let x = *self.b.get(self.at)?;
        self.at += 1;
        Some(x)
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.at).copied()
    }
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let end = self.at.checked_add(n)?;
        let s = self.b.get(self.at..end)?;
        self.at = end;
        Some(s)
    }
    fn uintvar(&mut self) -> Option<usize> {
        let mut v: usize = 0;
        for _ in 0..5 {
            let x = self.byte()?;
            v = v.checked_mul(128)?.checked_add(usize::from(x & 0x7F))?;
            if x & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }
    fn text(&mut self) -> Option<String> {
        if self.peek() == Some(0x7F) {
            self.at += 1;
        }
        let rest = self.b.get(self.at..)?;
        let end = rest.iter().position(|x| *x == 0)?;
        let s = String::from_utf8_lossy(rest.get(..end)?).to_string();
        self.at += end + 1;
        Some(s.trim_start_matches('"').to_string())
    }
    fn value_length(&mut self) -> Option<usize> {
        match self.byte()? {
            x if x < 31 => Some(usize::from(x)),
            31 => self.uintvar(),
            _ => None,
        }
    }
    fn long(&mut self) -> Option<i64> {
        let n = self.byte()?;
        if n > 8 {
            return None;
        }
        let mut v: i64 = 0;
        for x in self.take(usize::from(n))? {
            v = (v << 8) | i64::from(*x);
        }
        Some(v)
    }
    /// An encoded-string-value: a text, or a length, a charset and a text.
    fn encoded(&mut self) -> Option<String> {
        match self.peek()? {
            x if x <= 31 => {
                let len = self.value_length()?;
                let end = self.at.checked_add(len)?;
                // the charset (a short integer or a longer one), then the words
                let c = self.peek()?;
                if c & 0x80 != 0 {
                    self.at += 1;
                } else if c <= 30 {
                    self.long()?;
                }
                let s = self.text();
                self.at = end;
                s
            }
            _ => self.text(),
        }
    }
    /// Skips a value whose field isn't read.
    fn skip(&mut self) -> Option<()> {
        match self.peek()? {
            x if x <= 31 => {
                let len = self.value_length()?;
                self.take(len)?;
            }
            x if x < 0x80 => {
                self.text()?;
            }
            _ => self.at += 1,
        }
        Some(())
    }
    /// A content type: its media type (params skipped, except a name).
    fn content_type(&mut self) -> Option<(String, String)> {
        let x = self.peek()?;
        if x & 0x80 != 0 {
            self.at += 1;
            return Some((well_known(x & 0x7F), String::new()));
        }
        if x > 31 {
            return Some((self.text()?, String::new()));
        }
        let len = self.value_length()?;
        let end = self.at.checked_add(len)?;
        let m = self.peek()?;
        let media = if m & 0x80 != 0 {
            self.at += 1;
            well_known(m & 0x7F)
        } else {
            self.text()?
        };
        let mut name = String::new();
        while self.at < end {
            let p = self.byte()?;
            match p {
                // Name (0x05) and the newer Name (0x17)
                0x85 | 0x97 => name = self.text()?,
                // Charset, Type and the rest: integer or text values
                _ => self.skip()?,
            }
        }
        self.at = end;
        Some((media, name))
    }
}

fn well_known(x: u8) -> String {
    WELL_KNOWN
        .iter()
        .find(|(k, _)| *k == x)
        .map(|(_, v)| (*v).to_string())
        .unwrap_or_else(|| "application/octet-stream".into())
}

fn address(a: &str) -> String {
    a.split('/').next().unwrap_or("").trim().to_string()
}

/// Reads a PDU (a notice or a fetched message).
pub fn read(bytes: &[u8]) -> Option<Pdu> {
    let mut r = Reader { b: bytes, at: 0 };
    let mut p = Pdu::default();
    let mut multipart = false;
    while let Some(f) = r.byte() {
        if f & 0x80 == 0 {
            // an application header: name and value as text
            r.at -= 1;
            r.text()?;
            r.text()?;
            continue;
        }
        match f & 0x7F {
            0x0C => p.message_type = r.byte()?,
            0x18 => p.transaction = r.text()?,
            0x03 => p.location = r.text()?,
            0x16 => p.subject = r.encoded()?,
            0x05 => p.date = r.long()?,
            0x0E => p.size = r.long()?,
            0x17 => p.to.push(address(&r.encoded()?)),
            0x09 => {
                let len = r.value_length()?;
                let end = r.at.checked_add(len)?;
                if r.byte()? == 0x80 {
                    p.from = address(&r.encoded()?);
                }
                r.at = end;
            }
            0x04 => {
                let (media, _) = r.content_type()?;
                multipart = media.starts_with("application/vnd.wap.multipart");
                break;
            }
            _ => r.skip()?,
        }
    }
    if multipart {
        let n = r.uintvar()?;
        for _ in 0..n.min(100) {
            let hlen = r.uintvar()?;
            let dlen = r.uintvar()?;
            let hend = r.at.checked_add(hlen)?;
            let (ct, mut name) = r.content_type()?;
            // the part's headers: a content location names it when the type doesn't
            while r.at < hend {
                let h = r.byte()?;
                if h == 0x8E && name.is_empty() {
                    name = r.text()?;
                } else if h & 0x80 != 0 {
                    r.skip()?;
                } else {
                    r.at -= 1;
                    r.text()?;
                    r.text()?;
                }
            }
            r.at = hend;
            let data = r.take(dlen)?.to_vec();
            p.parts.push(Part {
                content_type: ct,
                name,
                data,
            });
        }
    }
    Some(p)
}

fn put_uintvar(out: &mut Vec<u8>, v: usize) {
    let mut groups = vec![(v & 0x7F) as u8];
    let mut rest = v >> 7;
    while rest > 0 {
        groups.push(((rest & 0x7F) as u8) | 0x80);
        rest >>= 7;
    }
    groups.reverse();
    out.extend(groups);
}

fn put_text(out: &mut Vec<u8>, s: &str) {
    if s.as_bytes().first().is_some_and(|b| *b >= 0x80) {
        out.push(0x7F);
    }
    out.extend(s.as_bytes().iter().filter(|b| **b != 0));
    out.push(0);
}

fn put_long(out: &mut Vec<u8>, v: i64) {
    let bytes = v.max(0).to_be_bytes();
    let first = bytes.iter().position(|b| *b != 0).unwrap_or(7);
    let rest = bytes.get(first..).unwrap_or(&[0]);
    out.push(rest.len() as u8);
    out.extend(rest);
}

fn put_value_length(out: &mut Vec<u8>, n: usize) {
    if n < 31 {
        out.push(n as u8);
    } else {
        out.push(31);
        put_uintvar(out, n);
    }
}

/// A number as MMS addresses it (`+61412345678/TYPE=PLMN`).
pub fn plmn(number: &str) -> String {
    let n: String = number
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    format!("{n}/TYPE=PLMN")
}

fn part_type(out: &mut Vec<u8>, p: &Part) {
    let known = WELL_KNOWN
        .iter()
        .find(|(_, v)| *v == p.content_type)
        .map(|(k, _)| *k);
    let mut ct = Vec::new();
    match known {
        Some(k) => ct.push(k | 0x80),
        None => put_text(&mut ct, &p.content_type),
    }
    if p.content_type.starts_with("text/") {
        // Charset = utf-8 (106)
        ct.extend([0x81, 0xEA]);
    }
    if !p.name.is_empty() {
        ct.push(0x85);
        put_text(&mut ct, &p.name);
    }
    put_value_length(out, ct.len());
    out.extend(ct);
}

/// The message to send (`m-send-req`): to `to`, with `parts`, as a mixed multipart.
pub fn send_req(transaction: &str, to: &[String], subject: &str, parts: &[Part]) -> Vec<u8> {
    let mut out = vec![0x8C, kind::SEND_REQ, 0x98];
    put_text(&mut out, transaction);
    out.extend([0x8D, 0x92]); // version 1.2
    out.extend([0x89, 0x01, 0x81]); // from: the carrier puts in my number
    for t in to {
        out.push(0x97);
        put_text(&mut out, &plmn(t));
    }
    if !subject.is_empty() {
        out.push(0x96);
        put_text(&mut out, subject);
    }
    out.extend([0x94, 0x81]); // delivery report: no
    out.extend([0x90, 0x81]); // read report: no
    out.extend([0x84, 0xA3]); // multipart.mixed
    put_uintvar(&mut out, parts.len());
    for p in parts {
        let mut headers = Vec::new();
        part_type(&mut headers, p);
        if !p.name.is_empty() {
            headers.push(0x8E); // Content-Location
            put_text(&mut headers, &p.name);
        }
        put_uintvar(&mut out, headers.len());
        put_uintvar(&mut out, p.data.len());
        out.extend(headers);
        out.extend(&p.data);
    }
    out
}

/// "Got it" to the carrier after a message was fetched (`m-notifyresp-ind`, status Retrieved).
pub fn notify_resp(transaction: &str) -> Vec<u8> {
    let mut out = vec![0x8C, kind::NOTIFYRESP_IND, 0x98];
    put_text(&mut out, transaction);
    out.extend([0x8D, 0x92, 0x95, 0x81]);
    out
}

/// A message for tests and for the screens: (date in seconds) as a fetched message with the given parts.
pub fn retrieve_conf(from: &str, date_secs: i64, parts: &[Part]) -> Vec<u8> {
    let mut out = vec![0x8C, kind::RETRIEVE_CONF, 0x98];
    put_text(&mut out, "t");
    out.extend([0x8D, 0x92, 0x85]);
    put_long(&mut out, date_secs);
    let mut from_v = vec![0x80];
    put_text(&mut from_v, &plmn(from));
    out.push(0x89);
    put_value_length(&mut out, from_v.len());
    out.extend(from_v);
    let mut body = send_req("", &[], "", parts);
    // reuse the parts' encoding: everything after the content type
    if let Some(at) = body.windows(2).position(|w| w == [0x84, 0xA3]) {
        out.extend(body.split_off(at));
    }
    out
}

/// How big a picture may be, from the carrier's limit (0.20.4's `mms_carrier_max`) or the usual 300 KB.
pub fn picture_limit(carrier_max: Option<i64>) -> usize {
    match carrier_max {
        Some(n) if n > 50_000 => n as usize,
        _ => 300 * 1024,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn uintvars_and_longs() {
        let mut v = Vec::new();
        put_uintvar(&mut v, 0x3FFF);
        assert_eq!(v, [0xFF, 0x7F]);
        let mut r = Reader { b: &v, at: 0 };
        assert_eq!(r.uintvar(), Some(0x3FFF));
        let mut l = Vec::new();
        put_long(&mut l, 1_797_377_400);
        let mut r = Reader { b: &l, at: 0 };
        assert_eq!(r.long(), Some(1_797_377_400));
    }

    #[test]
    fn a_notice_from_the_carrier() {
        // m-notification-ind: type, transaction, version, from, size, expiry, location
        let mut n = vec![0x8C, 0x82, 0x98];
        n.extend(b"abc123\0");
        n.extend([0x8D, 0x92, 0x89, 0x0E, 0x80]);
        n.extend(b"+61412345678\0");
        n.extend([0x8E, 0x02, 0x10, 0x00]);
        n.extend([0x88, 0x05, 0x81, 0x03, 0x02, 0xA3, 0x00]);
        n.extend([0x83]);
        n.extend(b"http://mms.example/abc\0");
        let p = read(&n).unwrap();
        assert_eq!(p.message_type, kind::NOTIFICATION_IND);
        assert_eq!(p.transaction, "abc123");
        assert_eq!(p.from, "+61412345678");
        assert_eq!(p.size, 0x1000);
        assert_eq!(p.location, "http://mms.example/abc");
    }

    #[test]
    fn send_and_read_back() {
        let parts = vec![
            Part {
                content_type: "text/plain".into(),
                name: "text_0.txt".into(),
                data: "Look at this".as_bytes().to_vec(),
            },
            Part {
                content_type: "image/jpeg".into(),
                name: "image_0.jpg".into(),
                data: vec![0xFF, 0xD8, 0xFF, 0xD9],
            },
        ];
        let req = send_req("T1", &["0412 345 678".into()], "", &parts);
        let back = read(&req).unwrap();
        assert_eq!(back.message_type, kind::SEND_REQ);
        assert_eq!(back.transaction, "T1");
        assert_eq!(back.to, vec!["0412345678".to_string()]);
        assert_eq!(back.parts.len(), 2);
        assert_eq!(back.parts[0].text().as_deref(), Some("Look at this"));
        assert!(back.parts[1].is_picture());
        assert_eq!(back.parts[1].data, vec![0xFF, 0xD8, 0xFF, 0xD9]);
        assert_eq!(back.parts[1].name, "image_0.jpg");
        let conf = retrieve_conf("+61400000000", 1000, &parts);
        let got = read(&conf).unwrap();
        assert_eq!(got.message_type, kind::RETRIEVE_CONF);
        assert_eq!(got.from, "+61400000000");
        assert_eq!(got.date, 1000);
        assert_eq!(got.parts.len(), 2);
    }

    #[test]
    fn broken_bytes_never_crash() {
        assert!(read(&[0x8C]).is_none());
        let req = send_req("T1", &["1".into()], "Hi", &[Part::default()]);
        for cut in 0..req.len() {
            let _ = read(&req[..cut]);
        }
        let _ = read(&[0x84, 0x1F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            notify_resp("x"),
            vec![0x8C, 0x83, 0x98, b'x', 0, 0x8D, 0x92, 0x95, 0x81]
        );
        assert_eq!(picture_limit(None), 307_200);
    }
}
