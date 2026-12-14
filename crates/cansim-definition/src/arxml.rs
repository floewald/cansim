//! Bounded, passive importer for the documented Cansim AUTOSAR 4 profile.
use crate::{
    DefinitionBundle, FrameDecodeOutcome, LinearConversion, MessageDefinition, SignalDefinition,
};
use cansim_core::{CanFrame, CanFrameForm, FdDataLength};
use quick_xml::{Reader, events::Event};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlImportError {
    pub reason: String,
}
impl fmt::Display for ArxmlImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ARXML profile: {}", self.reason)
    }
}
impl std::error::Error for ArxmlImportError {}
fn err<T>(s: impl Into<String>) -> Result<T, ArxmlImportError> {
    Err(ArxmlImportError { reason: s.into() })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlDefinition {
    channels: Vec<ArxmlChannel>,
    decoder: DefinitionBundle,
}
impl ArxmlDefinition {
    pub fn channels(&self) -> &[ArxmlChannel] {
        &self.channels
    }
    pub fn decode(&self, frame: &CanFrame) -> FrameDecodeOutcome {
        self.decoder.decode(frame)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArxmlChannel {
    name: String,
    path: String,
    messages: Vec<ArxmlMessage>,
}
impl ArxmlChannel {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn messages(&self) -> &[ArxmlMessage] {
        &self.messages
    }
}
pub type ArxmlMessage = MessageDefinition;
pub type ArxmlSignal = SignalDefinition;

#[derive(Debug, Default)]
struct Node {
    tag: String,
    text: String,
    attrs: BTreeMap<String, String>,
    children: Vec<Node>,
}
impl Node {
    fn one(&self, name: &str) -> Result<&Node, ArxmlImportError> {
        let mut found = self.children.iter().filter(|n| n.tag == name);
        let n = found.next().ok_or_else(|| ArxmlImportError {
            reason: format!("{} missing {name}", self.tag),
        })?;
        if found.next().is_some() {
            return err(format!("{} duplicates {name}", self.tag));
        }
        Ok(n)
    }
    fn value(&self, name: &str) -> Result<&str, ArxmlImportError> {
        Ok(self.one(name)?.text.trim())
    }
    fn number(&self, name: &str) -> Result<usize, ArxmlImportError> {
        {
            let value = self.value(name)?;
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return err(format!("invalid {name}"));
            }
            value.parse().map_err(|_| ArxmlImportError {
                reason: format!("invalid {name}"),
            })
        }
    }
    fn name(&self) -> Result<&str, ArxmlImportError> {
        let n = self.value("SHORT-NAME")?;
        if n.len() > 64 {
            return err("SHORT-NAME exceeds 64 bytes");
        }
        crate::require_identifier(n).map_err(|reason| ArxmlImportError { reason })?;
        Ok(n)
    }
}

// The closed grammar makes every unrecognized semantic element an error, even
// when it occurs on an otherwise unused object.
fn allowed(parent: &str, child: &str) -> bool {
    match parent {
        "AUTOSAR" => child == "AR-PACKAGES",
        "AR-PACKAGES" => child == "AR-PACKAGE",
        "AR-PACKAGE" => matches!(child, "SHORT-NAME" | "ELEMENTS" | "AR-PACKAGES"),
        "ELEMENTS" => matches!(
            child,
            "CAN-CLUSTER"
                | "CAN-FRAME"
                | "I-SIGNAL-I-PDU"
                | "I-SIGNAL"
                | "SYSTEM-SIGNAL"
                | "SW-BASE-TYPE"
                | "COMPU-METHOD"
                | "UNIT"
        ),
        "CAN-CLUSTER" => matches!(child, "SHORT-NAME" | "CAN-CLUSTER-VARIANTS"),
        "CAN-CLUSTER-VARIANTS" => child == "CAN-CLUSTER-CONDITIONAL",
        "CAN-CLUSTER-CONDITIONAL" => child == "PHYSICAL-CHANNELS",
        "PHYSICAL-CHANNELS" => child == "CAN-PHYSICAL-CHANNEL",
        "CAN-PHYSICAL-CHANNEL" => matches!(child, "SHORT-NAME" | "FRAME-TRIGGERINGS"),
        "FRAME-TRIGGERINGS" => child == "CAN-FRAME-TRIGGERING",
        "CAN-FRAME-TRIGGERING" => matches!(
            child,
            "SHORT-NAME"
                | "FRAME-REF"
                | "CAN-ADDRESSING-MODE"
                | "CAN-FRAME-RX-BEHAVIOR"
                | "CAN-FRAME-TX-BEHAVIOR"
                | "IDENTIFIER"
        ),
        "CAN-FRAME" => matches!(
            child,
            "SHORT-NAME" | "FRAME-LENGTH" | "PDU-TO-FRAME-MAPPINGS"
        ),
        "PDU-TO-FRAME-MAPPINGS" => child == "PDU-TO-FRAME-MAPPING",
        "PDU-TO-FRAME-MAPPING" => matches!(
            child,
            "SHORT-NAME" | "PACKING-BYTE-ORDER" | "PDU-REF" | "START-POSITION"
        ),
        "I-SIGNAL-I-PDU" => matches!(child, "SHORT-NAME" | "LENGTH" | "I-SIGNAL-TO-PDU-MAPPINGS"),
        "I-SIGNAL-TO-PDU-MAPPINGS" => child == "I-SIGNAL-TO-I-PDU-MAPPING",
        "I-SIGNAL-TO-I-PDU-MAPPING" => matches!(
            child,
            "SHORT-NAME" | "I-SIGNAL-REF" | "PACKING-BYTE-ORDER" | "START-POSITION"
        ),
        "I-SIGNAL" => matches!(
            child,
            "SHORT-NAME" | "LENGTH" | "NETWORK-REPRESENTATION-PROPS" | "SYSTEM-SIGNAL-REF"
        ),
        "NETWORK-REPRESENTATION-PROPS" => child == "SW-DATA-DEF-PROPS-VARIANTS",
        "SW-DATA-DEF-PROPS-VARIANTS" => child == "SW-DATA-DEF-PROPS-CONDITIONAL",
        "SW-DATA-DEF-PROPS-CONDITIONAL" => matches!(child, "BASE-TYPE-REF" | "COMPU-METHOD-REF"),
        "SYSTEM-SIGNAL" => matches!(child, "SHORT-NAME" | "PHYSICAL-PROPS"),
        "PHYSICAL-PROPS" => child == "SW-DATA-DEF-PROPS-VARIANTS",
        "COMPU-METHOD" => matches!(
            child,
            "SHORT-NAME" | "CATEGORY" | "UNIT-REF" | "COMPU-INTERNAL-TO-PHYS"
        ),
        "COMPU-INTERNAL-TO-PHYS" => child == "COMPU-SCALES",
        "COMPU-SCALES" => child == "COMPU-SCALE",
        "COMPU-SCALE" => matches!(
            child,
            "LOWER-LIMIT" | "UPPER-LIMIT" | "COMPU-CONST" | "COMPU-RATIONAL-COEFFS"
        ),
        "COMPU-RATIONAL-COEFFS" => matches!(child, "COMPU-NUMERATOR" | "COMPU-DENOMINATOR"),
        "COMPU-NUMERATOR" | "COMPU-DENOMINATOR" => child == "V",
        "UNIT" => matches!(child, "SHORT-NAME" | "DISPLAY-NAME"),
        "COMPU-CONST" => child == "VT",
        "SW-BASE-TYPE" => matches!(
            child,
            "SHORT-NAME" | "CATEGORY" | "BASE-TYPE-SIZE" | "BASE-TYPE-ENCODING"
        ),
        _ => false,
    }
}
fn is_xml_char(ch: char) -> bool {
    matches!(ch, '\u{9}' | '\u{a}' | '\u{d}' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

#[allow(clippy::collapsible_if)]
fn parse(source: &str) -> Result<Node, ArxmlImportError> {
    if !source.chars().all(is_xml_char) {
        return err("forbidden XML character");
    }
    if source.len() > 32768 {
        return err("source exceeds 32768 bytes");
    }
    let mut reader = Reader::from_str(source);
    reader.config_mut().check_end_names = true;
    reader.config_mut().expand_empty_elements = true;
    let mut stack: Vec<Node> = Vec::new();
    let mut root = None;
    let mut count = 0usize;
    let mut declaration = false;
    loop {
        let event = reader.read_event().map_err(|e| ArxmlImportError {
            reason: format!("XML: {e}"),
        })?;
        match event {
            Event::Decl(d) => {
                if declaration || root.is_some() || !stack.is_empty() {
                    return err("misplaced XML declaration");
                }
                declaration = true;
                let mut declaration_keys = BTreeSet::new();
                for attr in quick_xml::events::BytesStart::from_content(d.as_ref(), 3).attributes()
                {
                    let attr = attr.map_err(|e| ArxmlImportError {
                        reason: e.to_string(),
                    })?;
                    let key = attr.key.as_ref().to_owned();
                    if !matches!(key.as_str(), "version" | "encoding")
                        || !declaration_keys.insert(key)
                    {
                        return err("unsupported XML declaration attribute");
                    }
                }
                if d.version()
                    .map_err(|e| ArxmlImportError {
                        reason: e.to_string(),
                    })?
                    .as_ref()
                    != "1.0"
                {
                    return err("unsupported XML version");
                }
                if let Some(enc) = d.encoding() {
                    if enc
                        .map_err(|e| ArxmlImportError {
                            reason: e.to_string(),
                        })?
                        .as_ref()
                        != "UTF-8"
                    {
                        return err("unsupported XML encoding");
                    }
                }
                if d.standalone().is_some() {
                    return err("unsupported declaration attribute");
                }
            }
            Event::Start(e) | Event::Empty(e) => {
                count += 1;
                if count > 2048 || stack.len() >= 48 {
                    return err("XML element/depth limit exceeded");
                }
                let tag = e.name().as_ref().to_owned();
                if let Some(p) = stack.last() {
                    if !allowed(&p.tag, &tag) {
                        return err(format!("unsupported {} in {}", tag, p.tag));
                    }
                } else if tag != "AUTOSAR" || root.is_some() {
                    return err("expected one AUTOSAR root");
                }
                let mut node = Node {
                    tag,
                    ..Node::default()
                };
                for a in e.attributes() {
                    let a = a.map_err(|e| ArxmlImportError {
                        reason: e.to_string(),
                    })?;
                    let key = a.key.as_ref().to_owned();
                    let val = a
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|e| ArxmlImportError {
                            reason: e.to_string(),
                        })?
                        .into_owned();
                    if node.attrs.insert(key, val).is_some() {
                        return err("duplicate attribute");
                    }
                }
                if node.tag == "AUTOSAR" {
                    if node.attrs.len() != 3
                        || node.attrs.get("xmlns").map(String::as_str)
                            != Some("http://autosar.org/schema/r4.0")
                        || node.attrs.get("xmlns:xsi").map(String::as_str)
                            != Some("http://www.w3.org/2001/XMLSchema-instance")
                        || node.attrs.get("xsi:schemaLocation").map(String::as_str)
                            != Some("http://autosar.org/schema/r4.0 AUTOSAR_00046.xsd")
                    {
                        return err("unsupported namespace or schema metadata");
                    }
                } else if matches!(node.tag.as_str(), "LOWER-LIMIT" | "UPPER-LIMIT") {
                    if node.attrs.len() != 1
                        || node.attrs.get("INTERVAL-TYPE").map(String::as_str) != Some("CLOSED")
                    {
                        return err("limits require explicit CLOSED interval");
                    }
                } else if node.tag.ends_with("-REF") {
                    if node.attrs.len() != 1 || !node.attrs.contains_key("DEST") {
                        return err("reference requires only DEST");
                    }
                } else if !node.attrs.is_empty() {
                    return err(format!("unsupported attributes on {}", node.tag));
                }
                // Empty elements are deliberately treated as ordinary empty nodes.
                let empty = false;
                if empty {
                    if let Some(p) = stack.last_mut() {
                        p.children.push(node);
                    } else {
                        root = Some(node);
                    }
                } else {
                    stack.push(node);
                }
            }
            Event::End(_) => {
                let n = stack.pop().ok_or_else(|| ArxmlImportError {
                    reason: "unexpected end".into(),
                })?;
                if let Some(p) = stack.last_mut() {
                    p.children.push(n);
                } else if root.replace(n).is_some() {
                    return err("multiple roots");
                }
            }
            Event::Text(t) => {
                let s = t.as_ref();
                let s = quick_xml::escape::unescape(s).map_err(|e| ArxmlImportError {
                    reason: e.to_string(),
                })?;
                if let Some(n) = stack.last_mut() {
                    n.text.push_str(&s);
                } else if !s.trim().is_empty() {
                    return err("text outside root");
                }
            }
            Event::GeneralRef(r) => {
                let ch = match r.as_ref() {
                    "amp" => '&',
                    "lt" => '<',
                    "gt" => '>',
                    "quot" => '"',
                    "apos" => '\'',
                    _ => r
                        .resolve_char_ref()
                        .map_err(|e| ArxmlImportError {
                            reason: e.to_string(),
                        })?
                        .ok_or_else(|| ArxmlImportError {
                            reason: "declared entities are unsupported".into(),
                        })?,
                };
                if !is_xml_char(ch) {
                    return err("forbidden XML character reference");
                }
                stack
                    .last_mut()
                    .ok_or_else(|| ArxmlImportError {
                        reason: "reference outside root".into(),
                    })?
                    .text
                    .push(ch);
            }
            Event::Eof => break,
            _ => return err("unsupported XML construct"),
        }
    }
    if !stack.is_empty() {
        return err("unclosed XML");
    }
    root.ok_or_else(|| ArxmlImportError {
        reason: "missing root".into(),
    })
}
fn index<'a>(
    packages: &'a Node,
    prefix: &str,
    objects: &mut BTreeMap<String, &'a Node>,
) -> Result<(), ArxmlImportError> {
    for p in &packages.children {
        let path = format!("{prefix}/{}", p.name()?);
        if path.len() > 512 {
            return err("package path exceeds 512 bytes");
        }
        if objects.insert(path.clone(), p).is_some() {
            return err(format!("duplicate path {path}"));
        }
        if let Some(elements) = p.children.iter().find(|n| n.tag == "ELEMENTS") {
            for n in &elements.children {
                let key = format!("{path}/{}", n.name()?);
                if key.len() > 512 {
                    return err("object path exceeds 512 bytes");
                }
                if objects.insert(key.clone(), n).is_some() {
                    return err(format!("duplicate path {key}"));
                }
            }
        }
        if let Some(children) = p.children.iter().find(|n| n.tag == "AR-PACKAGES") {
            index(children, &path, objects)?;
        }
    }
    Ok(())
}
fn resolve<'a>(
    n: &Node,
    tag: &str,
    kind: &str,
    objects: &BTreeMap<String, &'a Node>,
) -> Result<&'a Node, ArxmlImportError> {
    let r = n.one(tag)?;
    if r.attrs.get("DEST").map(String::as_str) != Some(kind) {
        return err(format!("wrong DEST on {tag}"));
    }
    let path = r.text.trim();
    if path.len() > 512 {
        return err("reference path exceeds 512 bytes");
    }
    if !path.starts_with('/') {
        return err("reference must be absolute");
    }
    let found = objects.get(path).ok_or_else(|| ArxmlImportError {
        reason: format!("dangling reference {path}"),
    })?;
    if found.tag != kind {
        return err(format!("wrong referenced kind at {path}"));
    }
    Ok(found)
}
fn only(node: &Node, required: &[&str], repeated: &[&str]) -> Result<(), ArxmlImportError> {
    let leaf = matches!(
        node.tag.as_str(),
        "SHORT-NAME"
            | "FRAME-REF"
            | "CAN-ADDRESSING-MODE"
            | "CAN-FRAME-RX-BEHAVIOR"
            | "CAN-FRAME-TX-BEHAVIOR"
            | "IDENTIFIER"
            | "FRAME-LENGTH"
            | "PACKING-BYTE-ORDER"
            | "PDU-REF"
            | "START-POSITION"
            | "LENGTH"
            | "I-SIGNAL-REF"
            | "SYSTEM-SIGNAL-REF"
            | "BASE-TYPE-REF"
            | "CATEGORY"
            | "BASE-TYPE-SIZE"
            | "BASE-TYPE-ENCODING"
            | "COMPU-METHOD-REF"
            | "LOWER-LIMIT"
            | "UPPER-LIMIT"
            | "VT"
            | "V"
            | "UNIT-REF"
            | "DISPLAY-NAME"
    );
    if !node.text.trim().is_empty() && !leaf {
        return err(format!("mixed content in {}", node.tag));
    }
    for name in required {
        node.one(name)?;
    }
    for n in &node.children {
        if !required.contains(&n.tag.as_str()) && !repeated.contains(&n.tag.as_str()) {
            return err(format!("unexpected {} in {}", n.tag, node.tag));
        }
    }
    Ok(())
}
fn validate(n: &Node) -> Result<(), ArxmlImportError> {
    let (required, repeated): (&[&str], &[&str]) = match n.tag.as_str() {
        "AUTOSAR" => (&["AR-PACKAGES"], &[]),
        "AR-PACKAGES" => (&[], &["AR-PACKAGE"]),
        "AR-PACKAGE" => (&["SHORT-NAME"], &["ELEMENTS", "AR-PACKAGES"]),
        "ELEMENTS" => (
            &[],
            &[
                "CAN-CLUSTER",
                "CAN-FRAME",
                "I-SIGNAL-I-PDU",
                "I-SIGNAL",
                "SYSTEM-SIGNAL",
                "SW-BASE-TYPE",
                "COMPU-METHOD",
                "UNIT",
            ],
        ),
        "CAN-CLUSTER" => (&["SHORT-NAME", "CAN-CLUSTER-VARIANTS"], &[]),
        "CAN-CLUSTER-VARIANTS" => (&["CAN-CLUSTER-CONDITIONAL"], &[]),
        "CAN-CLUSTER-CONDITIONAL" => (&["PHYSICAL-CHANNELS"], &[]),
        "PHYSICAL-CHANNELS" => (&[], &["CAN-PHYSICAL-CHANNEL"]),
        "CAN-PHYSICAL-CHANNEL" => (&["SHORT-NAME", "FRAME-TRIGGERINGS"], &[]),
        "FRAME-TRIGGERINGS" => (&[], &["CAN-FRAME-TRIGGERING"]),
        "CAN-FRAME-TRIGGERING" => (
            &[
                "SHORT-NAME",
                "FRAME-REF",
                "CAN-ADDRESSING-MODE",
                "IDENTIFIER",
            ],
            &["CAN-FRAME-RX-BEHAVIOR", "CAN-FRAME-TX-BEHAVIOR"],
        ),
        "CAN-FRAME" => (
            &["SHORT-NAME", "FRAME-LENGTH", "PDU-TO-FRAME-MAPPINGS"],
            &[],
        ),
        "PDU-TO-FRAME-MAPPINGS" => (&["PDU-TO-FRAME-MAPPING"], &[]),
        "PDU-TO-FRAME-MAPPING" => (
            &[
                "SHORT-NAME",
                "PACKING-BYTE-ORDER",
                "PDU-REF",
                "START-POSITION",
            ],
            &[],
        ),
        "I-SIGNAL-I-PDU" => (&["SHORT-NAME", "LENGTH", "I-SIGNAL-TO-PDU-MAPPINGS"], &[]),
        "I-SIGNAL-TO-PDU-MAPPINGS" => (&[], &["I-SIGNAL-TO-I-PDU-MAPPING"]),
        "I-SIGNAL-TO-I-PDU-MAPPING" => (
            &[
                "SHORT-NAME",
                "I-SIGNAL-REF",
                "PACKING-BYTE-ORDER",
                "START-POSITION",
            ],
            &[],
        ),
        "I-SIGNAL" => (
            &[
                "SHORT-NAME",
                "LENGTH",
                "NETWORK-REPRESENTATION-PROPS",
                "SYSTEM-SIGNAL-REF",
            ],
            &[],
        ),
        "NETWORK-REPRESENTATION-PROPS" => (&["SW-DATA-DEF-PROPS-VARIANTS"], &[]),
        "SW-DATA-DEF-PROPS-VARIANTS" => (&["SW-DATA-DEF-PROPS-CONDITIONAL"], &[]),
        "SW-DATA-DEF-PROPS-CONDITIONAL" => (&[], &["BASE-TYPE-REF", "COMPU-METHOD-REF"]),
        "SYSTEM-SIGNAL" => (&["SHORT-NAME"], &["PHYSICAL-PROPS"]),
        "PHYSICAL-PROPS" => (&["SW-DATA-DEF-PROPS-VARIANTS"], &[]),
        "COMPU-METHOD" => (
            &["SHORT-NAME", "CATEGORY", "COMPU-INTERNAL-TO-PHYS"],
            &["UNIT-REF"],
        ),
        "COMPU-INTERNAL-TO-PHYS" => (&["COMPU-SCALES"], &[]),
        "COMPU-SCALES" => (&[], &["COMPU-SCALE"]),
        "COMPU-SCALE" => (
            &[],
            &[
                "LOWER-LIMIT",
                "UPPER-LIMIT",
                "COMPU-CONST",
                "COMPU-RATIONAL-COEFFS",
            ],
        ),
        "COMPU-RATIONAL-COEFFS" => (&["COMPU-NUMERATOR", "COMPU-DENOMINATOR"], &[]),
        "COMPU-NUMERATOR" | "COMPU-DENOMINATOR" => (&[], &["V"]),
        "UNIT" => (&["SHORT-NAME", "DISPLAY-NAME"], &[]),
        "COMPU-CONST" => (&["VT"], &[]),
        "SW-BASE-TYPE" => (
            &[
                "SHORT-NAME",
                "CATEGORY",
                "BASE-TYPE-SIZE",
                "BASE-TYPE-ENCODING",
            ],
            &[],
        ),
        _ => (&[], &[]),
    };
    only(n, required, repeated)?;
    if n.tag == "SW-DATA-DEF-PROPS-CONDITIONAL" && n.children.len() != 1 {
        return err("conditional properties require exactly one supported reference");
    }
    if n.tag == "COMPU-METHOD" && n.children.iter().filter(|c| c.tag == "UNIT-REF").count() > 1 {
        return err("duplicate UNIT-REF");
    }
    if n.tag == "SYSTEM-SIGNAL"
        && n.children
            .iter()
            .filter(|c| c.tag == "PHYSICAL-PROPS")
            .count()
            > 1
    {
        return err("duplicate physical properties");
    }
    if n.tag == "AR-PACKAGE" {
        for tag in ["ELEMENTS", "AR-PACKAGES"] {
            if n.children.iter().filter(|c| c.tag == tag).count() > 1 {
                return err(format!("duplicate {tag}"));
            }
        }
    }
    let mut child_names = BTreeSet::new();
    for c in &n.children {
        if c.children.iter().any(|x| x.tag == "SHORT-NAME") && !child_names.insert(c.name()?) {
            return err(format!("duplicate name in {}", n.tag));
        }
        validate(c)?;
    }
    Ok(())
}
// Classic is the existing implicit profile. FD requires both explicit tags;
// conflicting, partial or unknown behavior is never guessed from payload size.
fn trigger_form(trigger: &Node) -> Result<CanFrameForm, ArxmlImportError> {
    let rx: Vec<_> = trigger
        .children
        .iter()
        .filter(|n| n.tag == "CAN-FRAME-RX-BEHAVIOR")
        .collect();
    let tx: Vec<_> = trigger
        .children
        .iter()
        .filter(|n| n.tag == "CAN-FRAME-TX-BEHAVIOR")
        .collect();
    match (rx.as_slice(), tx.as_slice()) {
        ([], []) => Ok(CanFrameForm::ClassicData),
        ([rx], [tx]) if rx.text.trim() == "CAN-FD" && tx.text.trim() == "CAN-FD" => {
            Ok(CanFrameForm::FdData)
        }
        _ => err("FD requires exactly one CAN-FD RX behavior and TX behavior"),
    }
}
fn coefficient(text: &str) -> Result<i64, ArxmlImportError> {
    let text = text.trim();
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return err("linear coefficient must be a decimal integer");
    }
    let n: i64 = text.parse().map_err(|_| ArxmlImportError {
        reason: "invalid linear coefficient".into(),
    })?;
    if !(-1_000_000..=1_000_000).contains(&n) {
        return err("linear coefficient exceeds bounds");
    }
    Ok(n)
}
fn byte_order(n: &Node) -> Result<(), ArxmlImportError> {
    if n.value("PACKING-BYTE-ORDER")? != "MOST-SIGNIFICANT-BYTE-LAST" {
        return err("unsupported packing byte order");
    }
    Ok(())
}

pub fn import_arxml(source: &str) -> Result<ArxmlDefinition, ArxmlImportError> {
    let root = parse(source)?;
    validate(&root)?;
    let mut objects = BTreeMap::new();
    index(root.one("AR-PACKAGES")?, "", &mut objects)?;
    // Validate references and base-type semantics even in unused definitions;
    // an unsupported object must never silently become a valid import.
    #[allow(clippy::collapsible_match)]
    fn inspect(n: &Node, objects: &BTreeMap<String, &Node>) -> Result<(), ArxmlImportError> {
        match n.tag.as_str() {
            "CAN-FRAME-TRIGGERING" => {
                resolve(n, "FRAME-REF", "CAN-FRAME", objects)?;
                if n.value("CAN-ADDRESSING-MODE")? != "STANDARD" || n.number("IDENTIFIER")? > 2047 {
                    return err("unsupported trigger");
                }
            }
            "PDU-TO-FRAME-MAPPING" => {
                resolve(n, "PDU-REF", "I-SIGNAL-I-PDU", objects)?;
                byte_order(n)?;
            }
            "I-SIGNAL-TO-I-PDU-MAPPING" => {
                resolve(n, "I-SIGNAL-REF", "I-SIGNAL", objects)?;
                byte_order(n)?;
            }
            "I-SIGNAL" => {
                resolve(n, "SYSTEM-SIGNAL-REF", "SYSTEM-SIGNAL", objects)?;
            }
            "SW-DATA-DEF-PROPS-CONDITIONAL" => {
                if n.children[0].tag == "BASE-TYPE-REF" {
                    resolve(n, "BASE-TYPE-REF", "SW-BASE-TYPE", objects)?;
                } else {
                    resolve(n, "COMPU-METHOD-REF", "COMPU-METHOD", objects)?;
                }
            }
            "COMPU-METHOD" => {
                if n.children.iter().any(|c| c.tag == "UNIT-REF") {
                    resolve(n, "UNIT-REF", "UNIT", objects)?;
                }
            }
            "UNIT" => {
                let name = &n.one("DISPLAY-NAME")?.text;
                if name.is_empty()
                    || name.len() > 32
                    || name.trim() != name
                    || name.chars().any(char::is_control)
                {
                    return err(
                        "unit display name must be 1..=32 bytes without controls or surrounding whitespace",
                    );
                }
            }
            "SW-BASE-TYPE" => {
                if n.value("CATEGORY")? != "FIXED_LENGTH"
                    || n.value("BASE-TYPE-ENCODING")? != "NONE"
                    || n.number("BASE-TYPE-SIZE")? == 0
                {
                    return err("unsupported base type");
                }
            }
            _ => (),
        }
        for c in &n.children {
            inspect(c, objects)?;
        }
        Ok(())
    }
    inspect(&root, &objects)?;
    if objects.values().filter(|n| n.tag == "CAN-FRAME").count() > 16
        || objects.values().filter(|n| n.tag == "I-SIGNAL").count() > 16
    {
        return err("definition count exceeds profile limits");
    }
    let mut channels = Vec::new();
    for (path, cluster) in objects.iter().filter(|(_, n)| n.tag == "CAN-CLUSTER") {
        let physical = cluster
            .one("CAN-CLUSTER-VARIANTS")?
            .one("CAN-CLUSTER-CONDITIONAL")?
            .one("PHYSICAL-CHANNELS")?;
        for channel in &physical.children {
            let channel_path = format!("{path}/{}", channel.name()?);
            if channel_path.len() > 512 {
                return err("channel path exceeds 512 bytes");
            }
            channels.push((channel_path, channel));
        }
    }
    if channels.len() != 1 {
        return err("exactly one physical channel is required");
    }
    let (path, channel) = &channels[0];
    let mut messages = Vec::new();
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut signal_count = 0;
    let mut projected_entry_count = 0usize;
    let mut projected_label_bytes = 0usize;
    let mut used = BTreeSet::new();
    let triggers = &channel.one("FRAME-TRIGGERINGS")?.children;
    if triggers.is_empty() || triggers.len() > 16 {
        return err("message count must be 1..=16");
    }
    let mut trigger_names = BTreeSet::new();
    for trigger in triggers {
        if !trigger_names.insert(trigger.name()?) {
            return err("duplicate trigger name");
        }
        if trigger.value("CAN-ADDRESSING-MODE")? != "STANDARD" {
            return err("only STANDARD addressing supported");
        }
        let id = trigger.number("IDENTIFIER")?;
        if id > 2047 || !ids.insert(id) {
            return err("invalid or duplicate standard identifier");
        }
        let frame = resolve(trigger, "FRAME-REF", "CAN-FRAME", &objects)?;
        used.insert(std::ptr::from_ref(frame));
        let name = frame.name()?.to_owned();
        if !names.insert(name.clone()) {
            return err("duplicate message name");
        }
        let form = trigger_form(trigger)?;
        let length = frame.number("FRAME-LENGTH")?;
        if length == 0
            || (form == CanFrameForm::ClassicData && length > 8)
            || (form == CanFrameForm::FdData && FdDataLength::from_payload_length(length).is_err())
        {
            return err("invalid frame length for supported form");
        }
        let mapping = frame
            .one("PDU-TO-FRAME-MAPPINGS")?
            .one("PDU-TO-FRAME-MAPPING")?;
        mapping.name()?;
        byte_order(mapping)?;
        let pdu_start = mapping.number("START-POSITION")?;
        if pdu_start % 8 != 0 || pdu_start > length * 8 {
            return err("invalid PDU start");
        }
        let pdu = resolve(mapping, "PDU-REF", "I-SIGNAL-I-PDU", &objects)?;
        used.insert(std::ptr::from_ref(pdu));
        let pdu_length = pdu.number("LENGTH")?;
        if pdu_length > length || pdu_start + pdu_length * 8 > length * 8 {
            return err("PDU exceeds frame");
        }
        let mut signals: Vec<SignalDefinition> = Vec::new();
        let mut mapping_names = BTreeSet::new();
        let mut signal_names = BTreeSet::new();
        for m in &pdu.one("I-SIGNAL-TO-PDU-MAPPINGS")?.children {
            signal_count += 1;
            if signal_count > 16 {
                return err("signal count exceeds 16");
            }
            if !mapping_names.insert(m.name()?) {
                return err("duplicate signal mapping");
            }
            byte_order(m)?;
            let signal = resolve(m, "I-SIGNAL-REF", "I-SIGNAL", &objects)?;
            used.insert(std::ptr::from_ref(signal));
            let signal_name = signal.name()?.to_owned();
            if !signal_names.insert(signal_name.clone()) {
                return err("duplicate signal");
            }
            let bits = signal.number("LENGTH")?;
            let start = m.number("START-POSITION")?;
            if !(1..=16).contains(&bits) || start > pdu_length * 8 || start + bits > pdu_length * 8
            {
                return err("signal exceeds PDU or unsupported length");
            }
            let system = resolve(signal, "SYSTEM-SIGNAL-REF", "SYSTEM-SIGNAL", &objects)?;
            used.insert(std::ptr::from_ref(system));
            let (labels, conversion) = if let Some(physical) =
                system.children.iter().find(|n| n.tag == "PHYSICAL-PROPS")
            {
                let conditional = physical
                    .one("SW-DATA-DEF-PROPS-VARIANTS")?
                    .one("SW-DATA-DEF-PROPS-CONDITIONAL")?;
                let method = resolve(conditional, "COMPU-METHOD-REF", "COMPU-METHOD", &objects)?;
                used.insert(std::ptr::from_ref(method));
                let category = method.value("CATEGORY")?;
                let scales = &method
                    .one("COMPU-INTERNAL-TO-PHYS")?
                    .one("COMPU-SCALES")?
                    .children;
                if category == "LINEAR" {
                    if scales.len() != 1 {
                        return err("linear method requires exactly one scale");
                    }
                    let scale = &scales[0];
                    if scale.children.len() != 1 {
                        return err("linear scale must contain only rational coefficients");
                    }
                    let rational = scale.one("COMPU-RATIONAL-COEFFS")?;
                    let numerator = &rational.one("COMPU-NUMERATOR")?.children;
                    let denominator = &rational.one("COMPU-DENOMINATOR")?.children;
                    if numerator.len() != 2 || denominator.len() != 1 {
                        return err(
                            "linear method requires two numerator coefficients and one denominator",
                        );
                    }
                    let offset = coefficient(&numerator[0].text)?;
                    let factor = coefficient(&numerator[1].text)?;
                    let divisor = coefficient(&denominator[0].text)?;
                    if divisor <= 0 {
                        return err("linear denominator must be positive");
                    }
                    let unit = if method.children.iter().any(|c| c.tag == "UNIT-REF") {
                        let unit = resolve(method, "UNIT-REF", "UNIT", &objects)?;
                        used.insert(std::ptr::from_ref(unit));
                        Some(unit.one("DISPLAY-NAME")?.text.clone())
                    } else {
                        None
                    };
                    (
                        BTreeMap::new(),
                        Some(LinearConversion {
                            offset_numerator: offset,
                            factor_numerator: factor,
                            denominator: divisor as u64,
                            unit,
                        }),
                    )
                } else if category == "TEXTTABLE" {
                    if method.children.iter().any(|c| c.tag == "UNIT-REF") {
                        return err("unit on TEXTTABLE is unsupported");
                    }
                    if scales.is_empty() || scales.len() > 8 {
                        return err("text table must contain 1..=8 entries");
                    }
                    let mut labels = BTreeMap::new();
                    for scale in scales {
                        if scale.children.len() != 3 {
                            return err("text table scale requires closed points and constant");
                        }
                        let low = scale.number("LOWER-LIMIT")?;
                        let high = scale.number("UPPER-LIMIT")?;
                        if low != high || low >= (1usize << bits) {
                            return err("text table point is not representable or is a range");
                        }
                        let label = &scale.one("COMPU-CONST")?.one("VT")?.text;
                        if label.is_empty()
                            || label.len() > 64
                            || label.trim() != label
                            || label.chars().any(char::is_control)
                        {
                            return err(
                                "text table label must be 1..=64 bytes without controls or surrounding whitespace",
                            );
                        }
                        if labels.insert(low as u64, label.clone()).is_some() {
                            return err("duplicate text table value");
                        }
                        projected_entry_count += 1;
                        projected_label_bytes += label.len();
                        if projected_entry_count > 64 || projected_label_bytes > 2048 {
                            return err("projected text table size exceeds profile limits");
                        }
                    }
                    (labels, None)
                } else {
                    return err("unsupported compu method category");
                }
            } else {
                (BTreeMap::new(), None)
            };
            let props = signal
                .one("NETWORK-REPRESENTATION-PROPS")?
                .one("SW-DATA-DEF-PROPS-VARIANTS")?
                .one("SW-DATA-DEF-PROPS-CONDITIONAL")?;
            let base = resolve(props, "BASE-TYPE-REF", "SW-BASE-TYPE", &objects)?;
            used.insert(std::ptr::from_ref(base));
            if base.value("CATEGORY")? != "FIXED_LENGTH"
                || base.value("BASE-TYPE-ENCODING")? != "NONE"
                || base.number("BASE-TYPE-SIZE")? < bits
            {
                return err("unsupported base type");
            }
            let s = SignalDefinition {
                name: signal_name,
                // PDU and signal bounds above guarantee a frame position in 0..512.
                start_bit: (pdu_start + start) as u16,
                bit_length: bits as u8,
                declared_minimum: 0,
                declared_maximum: (1u64 << bits) - 1,
                unit: String::new(),
                labels,
                conversion,
            };
            if signals.iter().any(|other| crate::fields_overlap(other, &s)) {
                return err("overlapping signals");
            }
            signals.push(s);
        }
        if signals.is_empty() {
            return err("PDU requires signals");
        }
        messages.push(MessageDefinition {
            identifier: id as u32,
            name,
            payload_length: length as u8,
            frame_form: form,
            signals,
        });
    }
    // Objects outside the selected reference graph have no decoded interpretation.
    // Refuse them rather than silently accepting unvalidated layouts or semantics.
    for object in objects.values() {
        if matches!(
            object.tag.as_str(),
            "CAN-FRAME"
                | "I-SIGNAL-I-PDU"
                | "I-SIGNAL"
                | "SYSTEM-SIGNAL"
                | "SW-BASE-TYPE"
                | "COMPU-METHOD"
                | "UNIT"
        ) && !used.contains(&std::ptr::from_ref(*object))
        {
            return err(format!("unreferenced {} is unsupported", object.tag));
        }
    }
    let decoder = DefinitionBundle {
        messages: messages.clone(),
    };
    Ok(ArxmlDefinition {
        channels: vec![ArxmlChannel {
            name: channel.name()?.to_owned(),
            path: path.clone(),
            messages,
        }],
        decoder,
    })
}
