//! Just enough XML for WebDAV: a small tree with resolved namespaces, the multistatus answer read
//! from it, and escaping for the request bodies.

use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::reader::NsReader;

pub const DAV: &str = "DAV:";
pub const CALDAV: &str = "urn:ietf:params:xml:ns:caldav";
pub const CARDDAV: &str = "urn:ietf:params:xml:ns:carddav";
pub const CS: &str = "http://calendarserver.org/ns/";
pub const APPLE: &str = "http://apple.com/ns/ical/";

#[derive(Debug, Default, Clone)]
pub struct Element {
    pub ns: String,
    pub name: String,
    pub text: String,
    /// The attribute `name`, the only one WebDAV needs here (`<C:comp name="VTODO"/>`).
    pub attr_name: Option<String>,
    pub children: Vec<Element>,
}

impl Element {
    pub fn is(&self, ns: &str, name: &str) -> bool {
        self.ns == ns && self.name == name
    }

    pub fn child(&self, ns: &str, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.is(ns, name))
    }

    pub fn all<'a>(&'a self, ns: &'a str, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |c| c.is(ns, name))
    }

    /// The text of the first `href` below this element.
    pub fn href(&self) -> Option<&str> {
        self.child(DAV, "href").map(|h| h.text.trim())
    }
}

/// Reads a document into its root element.
pub fn parse(source: &str) -> Result<Element, String> {
    let mut reader = NsReader::from_str(source);
    let mut stack: Vec<Element> = vec![Element::default()];
    loop {
        let (ns, event) = reader.read_resolved_event().map_err(|e| e.to_string())?;
        match event {
            Event::Start(e) => {
                stack.push(element(ns, &e));
            }
            Event::Empty(e) => {
                let element = element(ns, &e);
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(element);
                }
            }
            Event::End(_) => {
                let done = stack.pop().ok_or("unbalanced XML")?;
                stack
                    .last_mut()
                    .ok_or("unbalanced XML")?
                    .children
                    .push(done);
            }
            Event::Text(t) => {
                let text = t.decode().map_err(|e| e.to_string())?;
                push_text(&mut stack, &text);
            }
            Event::CData(t) => {
                let text = t.decode().map_err(|e| e.to_string())?;
                push_text(&mut stack, &text);
            }
            Event::GeneralRef(r) => {
                let text = match r.resolve_char_ref().map_err(|e| e.to_string())? {
                    Some(c) => c.to_string(),
                    None => match r.decode().map_err(|e| e.to_string())?.as_ref() {
                        "amp" => "&".into(),
                        "lt" => "<".into(),
                        "gt" => ">".into(),
                        "quot" => "\"".into(),
                        "apos" => "'".into(),
                        other => format!("&{other};"),
                    },
                };
                push_text(&mut stack, &text);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut root = stack.pop().ok_or("empty XML")?;
    if !stack.is_empty() {
        return Err("unbalanced XML".into());
    }
    root.children.pop().ok_or_else(|| "empty XML".into())
}

fn element(ns: ResolveResult, e: &quick_xml::events::BytesStart) -> Element {
    Element {
        ns: namespace(ns),
        name: String::from_utf8_lossy(e.local_name().as_ref()).into_owned(),
        attr_name: e
            .attributes()
            .flatten()
            .find(|a| a.key.local_name().as_ref() == b"name")
            .and_then(|a| a.unescape_value().ok().map(|v| v.into_owned())),
        ..Element::default()
    }
}

fn namespace(ns: ResolveResult) -> String {
    match ns {
        ResolveResult::Bound(n) => String::from_utf8_lossy(n.as_ref()).into_owned(),
        _ => String::new(),
    }
}

fn push_text(stack: &mut [Element], text: &str) {
    if let Some(top) = stack.last_mut() {
        top.text.push_str(text);
    }
}

/// One `response` of a multistatus answer.
#[derive(Debug)]
pub struct Response {
    pub href: String,
    /// The status of the response itself (sync: 404 for a removed entry).
    pub status: Option<u16>,
    /// The properties found (`200` propstats only).
    pub props: Vec<Element>,
}

impl Response {
    pub fn prop(&self, ns: &str, name: &str) -> Option<&Element> {
        self.props.iter().find(|p| p.is(ns, name))
    }

    pub fn text(&self, ns: &str, name: &str) -> Option<String> {
        self.prop(ns, name)
            .map(|p| p.text.trim().to_string())
            .filter(|t| !t.is_empty())
    }
}

/// The responses of a multistatus answer and its `sync-token`, if any.
pub fn multistatus(source: &str) -> Result<(Vec<Response>, Option<String>), String> {
    let root = parse(source)?;
    if !root.is(DAV, "multistatus") {
        return Err(format!("expected multistatus, got {}", root.name));
    }
    let responses = root
        .all(DAV, "response")
        .filter_map(|r| {
            Some(Response {
                href: r.href()?.to_string(),
                status: r.child(DAV, "status").and_then(|s| status(&s.text)),
                props: r
                    .all(DAV, "propstat")
                    .filter(|ps| {
                        ps.child(DAV, "status")
                            .and_then(|s| status(&s.text))
                            .is_some_and(|s| (200..300).contains(&s))
                    })
                    .filter_map(|ps| ps.child(DAV, "prop"))
                    .flat_map(|p| p.children.iter().cloned())
                    .collect(),
            })
        })
        .collect();
    let token = root
        .child(DAV, "sync-token")
        .map(|t| t.text.trim().to_string());
    Ok((responses, token))
}

/// `HTTP/1.1 404 Not Found` → 404.
fn status(line: &str) -> Option<u16> {
    line.split_whitespace().nth(1)?.parse().ok()
}

pub fn escape(text: &str) -> String {
    quick_xml::escape::escape(text).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_multistatus_with_prefixes_entities_and_cdata() {
        let doc = r#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav">
  <d:response>
    <d:href>/anna/daylet/a.ics</d:href>
    <d:propstat><d:prop><d:getetag>"1"</d:getetag>
      <c:calendar-data>BEGIN:VTODO&#13;
SUMMARY:Tom &amp; Jerry</c:calendar-data></d:prop>
      <d:status>HTTP/1.1 200 OK</d:status></d:propstat>
    <d:propstat><d:prop><d:displayname/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>
  </d:response>
  <response xmlns="DAV:"><href>/anna/daylet/b.ics</href><status>HTTP/1.1 404 Not Found</status></response>
  <d:response><d:href>/x</d:href><d:propstat><d:prop><c:calendar-data><![CDATA[<raw>]]></c:calendar-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
  <d:sync-token>http://radicale/sync/42</d:sync-token>
</d:multistatus>"#;
        let (responses, token) = multistatus(doc).unwrap();
        assert_eq!(token.as_deref(), Some("http://radicale/sync/42"));
        assert_eq!(responses.len(), 3);
        let a = &responses[0];
        assert_eq!(a.href, "/anna/daylet/a.ics");
        assert_eq!(a.text(DAV, "getetag").as_deref(), Some("\"1\""));
        assert_eq!(
            a.prop(CALDAV, "calendar-data").unwrap().text,
            "BEGIN:VTODO\r\nSUMMARY:Tom & Jerry"
        );
        assert!(a.prop(DAV, "displayname").is_none());
        assert_eq!(responses[1].status, Some(404));
        assert_eq!(
            responses[2].prop(CALDAV, "calendar-data").unwrap().text,
            "<raw>"
        );
    }
}
