//! Bounded Jira Cloud v3 wire adapter. No production HTTP/auth implementation.
use cansim_application::{
    MAX_TICKET_BYTES, TicketError, TicketRemote, TicketSnapshot, ticket_source_digest,
    valid_ticket_id, valid_ticket_key,
};
use serde::{
    Deserialize,
    de::{self, MapAccess, SeqAccess, Visitor},
};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: &'static str,
    pub path: String,
    pub body: Option<String>,
}
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
    pub retry_after: Option<String>,
}
#[derive(Debug, Clone)]
pub struct TransportFailure;
/// Host-bound origin, credentials and deadlines are outside ticket data. A live
/// implementation must cap response reads and never automatically redirect or
/// retry requests. Only controlled fixture transports exist in this slice.
pub trait HttpTransport {
    fn execute(&mut self, request: HttpRequest) -> Result<HttpResponse, TransportFailure>;
}
pub struct JiraCloud<T> {
    site: String,
    transport: T,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JiraComment {
    pub id: String,
    pub updated: String,
    pub body_json: String,
}
impl<T: HttpTransport> JiraCloud<T> {
    pub fn new(site: &str, transport: T) -> Result<Self, TicketError> {
        validate_site(site)?;
        Ok(Self {
            site: site.into(),
            transport,
        })
    }
    pub fn transport(&self) -> &T {
        &self.transport
    }
    fn get(&mut self, path: String) -> Result<HttpResponse, TicketError> {
        let reply = self
            .transport
            .execute(HttpRequest {
                method: "GET",
                path,
                body: None,
            })
            .map_err(|_| TicketError::Transport)?;
        check_status(&reply, 200)?;
        if reply.body.len() > MAX_TICKET_BYTES {
            return Err(TicketError::Invalid("HTTP response exceeds 32768 bytes"));
        }
        Ok(reply)
    }
    pub fn comments(&mut self, key: &str) -> Result<Vec<JiraComment>, TicketError> {
        check_key(key)?;
        let mut comments = Vec::<JiraComment>::new();
        let mut total = None;
        // At most four page requests and 64 comments. A changing/incomplete
        // collection refuses instead of claiming a complete imported history.
        for _ in 0..4 {
            let offset = comments.len();
            let reply = self.get(format!(
                "/rest/api/3/issue/{key}/comment?startAt={offset}&maxResults=20"
            ))?;
            let page = parse(&reply.body)?;
            let start = page["startAt"]
                .as_u64()
                .ok_or(TicketError::Invalid("missing page start"))?;
            let count = page["total"]
                .as_u64()
                .ok_or(TicketError::Invalid("missing page total"))?;
            let max = page["maxResults"]
                .as_u64()
                .ok_or(TicketError::Invalid("missing page limit"))?;
            let rows = page["comments"]
                .as_array()
                .ok_or(TicketError::Invalid("missing comments"))?;
            if start != offset as u64
                || count > 64
                || total.is_some_and(|old| old != count)
                || !(1..=20).contains(&max)
                || rows.len() as u64 > max
                || offset as u64 + rows.len() as u64 > count
                || (rows.is_empty() && (offset as u64) < count)
            {
                return Err(TicketError::Invalid(
                    "inconsistent or excessive comment pagination",
                ));
            }
            total = Some(count);
            for row in rows {
                let id = required_text(row, "id", 32)?;
                if !valid_ticket_id(&id) || comments.iter().any(|c| c.id == id) {
                    return Err(TicketError::Invalid("invalid or duplicate comment id"));
                }
                comments.push(JiraComment {
                    id,
                    updated: required_text(row, "updated", 64)?,
                    body_json: raw_field(row, "body")?,
                });
            }
            if comments.len() as u64 == count {
                return Ok(comments);
            }
        }
        Err(TicketError::Invalid(
            "comment page limit reached; history is incomplete",
        ))
    }
}
impl<T: HttpTransport> TicketRemote for JiraCloud<T> {
    fn site_id(&self) -> &str {
        &self.site
    }
    fn fetch(
        &mut self,
        key: &str,
        acceptance_field: Option<&str>,
    ) -> Result<TicketSnapshot, TicketError> {
        check_key(key)?;
        check_field(acceptance_field)?;
        let fields = format!(
            "summary,description,updated{}",
            acceptance_field
                .map(|f| format!(",{f}"))
                .unwrap_or_default()
        );
        let reply = self.get(format!("/rest/api/3/issue/{key}?fields={fields}"))?;
        import_issue(&self.site, key, acceptance_field, &reply.body)
    }
    fn publish(&mut self, id: &str, text: &str) -> Result<String, TicketError> {
        if !valid_ticket_id(id) || text.trim().is_empty() || text.len() > 4096 {
            return Err(TicketError::Invalid("invalid comment target/body"));
        }
        let body = comment_body(text);
        let reply = self
            .transport
            .execute(HttpRequest {
                method: "POST",
                path: format!("/rest/api/3/issue/{id}/comment"),
                body: Some(body),
            })
            .map_err(|_| TicketError::UncertainWrite)?;
        // Transport failure, server error, redirects and malformed success can
        // hide an accepted POST. No retry or invented comment receipt follows.
        if reply.status != 201 {
            if (400..500).contains(&reply.status) {
                check_status(&reply, 201)?;
            }
            return Err(TicketError::UncertainWrite);
        }
        let value = parse(&reply.body).map_err(|_| TicketError::UncertainWrite)?;
        let id = required_text(&value, "id", 32).map_err(|_| TicketError::UncertainWrite)?;
        if !valid_ticket_id(&id) {
            return Err(TicketError::UncertainWrite);
        }
        Ok(id)
    }
}
pub fn comment_body(text: &str) -> String {
    json!({"body":{"type":"doc","version":1,"content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]}}).to_string()
}
/// Offline import: body bytes are retained; URLs, ADF and prose remain inert.
pub fn import_issue(
    site: &str,
    key: &str,
    acceptance_field: Option<&str>,
    source: &str,
) -> Result<TicketSnapshot, TicketError> {
    validate_site(site)?;
    check_key(key)?;
    check_field(acceptance_field)?;
    let value = parse(source)?;
    let fields = value
        .get("fields")
        .filter(|v| v.is_object())
        .ok_or(TicketError::Invalid("missing issue fields"))?;
    let description = fields
        .get("description")
        .ok_or(TicketError::Invalid("missing description"))?;
    if !(description.is_null()
        || (description["type"] == "doc"
            && description["version"] == 1
            && description["content"].is_array()))
    {
        return Err(TicketError::Invalid(
            "description requires a Jira Cloud v3 ADF document or null",
        ));
    }
    let actual_key = required_text(&value, "key", 64)?;
    if actual_key != key {
        return Err(TicketError::Invalid(
            "issue key changed; explicitly select the returned issue",
        ));
    }
    let snapshot = TicketSnapshot {
        site_id: site.into(),
        issue_id: required_text(&value, "id", 32)?,
        key: actual_key,
        updated: required_text(fields, "updated", 64)?,
        summary: required_text(fields, "summary", 512)?,
        description_json: raw_field(fields, "description")?,
        acceptance_field: acceptance_field.map(str::to_owned),
        acceptance_json: acceptance_field.map(|f| raw_field(fields, f)).transpose()?,
        original_json: source.into(),
        source_digest: ticket_source_digest(source),
    };
    snapshot.validate()?;
    Ok(snapshot)
}
fn validate_site(site: &str) -> Result<(), TicketError> {
    if site.is_empty() || site.len() > 128 || site.chars().any(char::is_control) {
        Err(TicketError::Invalid("invalid configured site label"))
    } else {
        Ok(())
    }
}
fn check_key(key: &str) -> Result<(), TicketError> {
    if valid_ticket_key(key) {
        Ok(())
    } else {
        Err(TicketError::Invalid("invalid exact Jira issue key"))
    }
}
fn check_field(field: Option<&str>) -> Result<(), TicketError> {
    if field.is_some_and(|f| {
        f.len() > 64
            || !f
                .strip_prefix("customfield_")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    }) {
        Err(TicketError::Invalid(
            "acceptance field must be an explicit customfield_N id",
        ))
    } else {
        Ok(())
    }
}
fn check_status(reply: &HttpResponse, expected: u16) -> Result<(), TicketError> {
    if reply.status == expected {
        return Ok(());
    }
    Err(match reply.status {
        401 | 403 => TicketError::Denied,
        404 => TicketError::NotFound,
        429 => TicketError::RateLimited {
            retry_after_seconds: reply.retry_after.as_ref().and_then(|s| s.parse().ok()),
        },
        s => TicketError::RemoteStatus(s),
    })
}
fn required_text(value: &Value, key: &str, max: usize) -> Result<String, TicketError> {
    let text = value
        .get(key)
        .and_then(Value::as_str)
        .ok_or(TicketError::Invalid("required ticket text field absent"))?;
    if text.is_empty() || text.len() > max {
        return Err(TicketError::Invalid("invalid ticket text length"));
    }
    Ok(text.into())
}
fn raw_field(value: &Value, key: &str) -> Result<String, TicketError> {
    value
        .get(key)
        .map(Value::to_string)
        .ok_or(TicketError::Invalid("selected ticket field absent"))
}
// Reject duplicate keys before Value can collapse identities or rich-text data.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Unique;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON with unique object keys")
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Unique, E> {
                Ok(Unique(json!(v)))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Unique, E> {
                Ok(Unique(json!(v)))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Unique, E> {
                Ok(Unique(json!(v)))
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Unique, E> {
                Ok(Unique(json!(v)))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Unique, E> {
                Ok(Unique(json!(v)))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                let mut out = vec![];
                while let Some(v) = seq.next_element::<Unique>()? {
                    out.push(v.0);
                }
                Ok(Unique(Value::Array(out)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut out = serde_json::Map::new();
                while let Some((k, v)) = map.next_entry::<String, Unique>()? {
                    if out.insert(k, v.0).is_some() {
                        return Err(de::Error::custom("duplicate key"));
                    }
                }
                Ok(Unique(Value::Object(out)))
            }
        }
        d.deserialize_any(V)
    }
}
fn parse(source: &str) -> Result<Value, TicketError> {
    if source.len() > MAX_TICKET_BYTES {
        return Err(TicketError::Invalid("response exceeds 32768 bytes"));
    }
    serde_json::from_str::<Unique>(source)
        .map(|v| v.0)
        .map_err(|_| TicketError::Invalid("invalid or duplicate-key JSON"))
}
