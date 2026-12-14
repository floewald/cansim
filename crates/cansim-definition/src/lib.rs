#![forbid(unsafe_code)]

//! A deliberately narrow, pure CAN-definition decoder.
//!
//! This crate implements the bounded DBC and ARXML profiles documented in
//! the engineering plans. It derives interpretations from immutable raw frames;
//! it is not a general database parser or an ECU command validator.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use cansim_core::{CanFrame, CanFrameForm};

/// One immutable imported CAN definition bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionBundle {
    messages: Vec<MessageDefinition>,
}

impl DefinitionBundle {
    /// Returns messages in stable declaration order.
    #[must_use]
    pub fn messages(&self) -> &[MessageDefinition] {
        &self.messages
    }

    /// Decodes a raw frame without modifying it or granting it any fixture
    /// authority. A numeric value outside its declared display range remains a
    /// decoded sample with a visible warning.
    #[must_use]
    pub fn decode(&self, frame: &CanFrame) -> FrameDecodeOutcome {
        if !frame.identifier().is_standard() {
            return FrameDecodeOutcome::NoMatchingMessage;
        }

        let Some(message) = self
            .messages
            .iter()
            .find(|message| message.identifier == frame.identifier().raw())
        else {
            return FrameDecodeOutcome::NoMatchingMessage;
        };

        if frame.form() != message.frame_form {
            return FrameDecodeOutcome::Rejected {
                message_name: message.name.clone(),
                reason: StructuralRejection::WrongFrameForm {
                    expected: message.frame_form,
                    actual: frame.form(),
                },
            };
        }

        let payload = frame
            .payload()
            .expect("supported Classic and FD data frames expose a payload");
        if payload.len() != usize::from(message.payload_length) {
            return FrameDecodeOutcome::Rejected {
                message_name: message.name.clone(),
                reason: StructuralRejection::WrongPayloadLength {
                    expected: message.payload_length,
                    actual: payload.len(),
                },
            };
        }

        let samples = message
            .signals
            .iter()
            .map(|signal| signal.decode(payload))
            .collect();

        FrameDecodeOutcome::Decoded(DecodedMessage {
            message_name: message.name.clone(),
            samples,
        })
    }
}

/// One standard CAN message in the locked profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageDefinition {
    identifier: u32,
    name: String,
    payload_length: u8,
    frame_form: CanFrameForm,
    signals: Vec<SignalDefinition>,
}

impl MessageDefinition {
    /// Returns the standard numeric CAN identifier.
    #[must_use]
    pub const fn identifier(&self) -> u32 {
        self.identifier
    }

    /// Returns the imported message name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the exact required frame form.
    #[must_use]
    pub const fn frame_form(&self) -> CanFrameForm {
        self.frame_form
    }

    /// Returns the exact required CAN payload length.
    #[must_use]
    pub const fn payload_length(&self) -> u8 {
        self.payload_length
    }

    /// Returns signals in their stable declaration order.
    #[must_use]
    pub fn signals(&self) -> &[SignalDefinition] {
        &self.signals
    }
}

/// An exact linear interpretation, imported separately from raw encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinearConversion {
    offset_numerator: i64,
    factor_numerator: i64,
    denominator: u64,
    unit: Option<String>,
}

impl LinearConversion {
    /// Constant numerator coefficient in `(offset + factor * raw) / denominator`.
    #[must_use]
    pub const fn offset_numerator(&self) -> i64 {
        self.offset_numerator
    }
    /// Linear numerator coefficient.
    #[must_use]
    pub const fn factor_numerator(&self) -> i64 {
        self.factor_numerator
    }
    /// Strictly positive denominator coefficient.
    #[must_use]
    pub const fn denominator(&self) -> u64 {
        self.denominator
    }
    /// Optional unit for the converted interpretation, not the raw value.
    #[must_use]
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }

    fn apply(&self, raw: u64) -> ExactPhysicalValue {
        // Only the bounded ARXML profile constructs conversions: raw fits u16
        // and coefficients fit ±1,000,000, making this calculation fit i64.
        let raw = i64::try_from(raw).expect("bounded conversion raw value");
        let numerator = self.offset_numerator + self.factor_numerator * raw;
        let mut a = numerator.unsigned_abs();
        let mut b = self.denominator;
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let divisor = a;
        let numerator = numerator / i64::try_from(divisor).expect("bounded divisor");
        let denominator = self.denominator / divisor;
        let mut residue = denominator;
        while residue.is_multiple_of(2) {
            residue /= 2;
        }
        while residue.is_multiple_of(5) {
            residue /= 5;
        }
        let display = if residue != 1 {
            format!("{numerator}/{denominator}")
        } else {
            let absolute = numerator.unsigned_abs();
            let mut value = format!(
                "{}{}",
                if numerator < 0 { "-" } else { "" },
                absolute / denominator
            );
            let mut remainder = absolute % denominator;
            if remainder != 0 {
                value.push('.');
                while remainder != 0 {
                    remainder *= 10;
                    value.push(char::from(
                        b'0' + u8::try_from(remainder / denominator).expect("decimal digit"),
                    ));
                    remainder %= denominator;
                }
            }
            value
        };
        ExactPhysicalValue {
            numerator,
            denominator,
            display,
            unit: self.unit.clone(),
        }
    }
}

/// Exact reduced conversion result; the original raw sample remains separate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactPhysicalValue {
    numerator: i64,
    denominator: u64,
    display: String,
    unit: Option<String>,
}
impl ExactPhysicalValue {
    /// Signed numerator of the reduced rational value.
    #[must_use]
    pub const fn numerator(&self) -> i64 {
        self.numerator
    }
    /// Positive denominator of the reduced rational value.
    #[must_use]
    pub const fn denominator(&self) -> u64 {
        self.denominator
    }
    /// Exact finite decimal where possible, otherwise a reduced fraction.
    #[must_use]
    pub fn display(&self) -> &str {
        &self.display
    }
    /// Unit belonging to this converted interpretation, if supplied.
    #[must_use]
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }
}

/// One unsigned Intel/little-endian signal definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignalDefinition {
    name: String,
    start_bit: u16,
    bit_length: u8,
    declared_minimum: u64,
    declared_maximum: u64,
    unit: String,
    labels: BTreeMap<u64, String>,
    conversion: Option<LinearConversion>,
}

impl SignalDefinition {
    /// Returns the imported signal name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the bit offset in the full CAN frame, not within a PDU.
    #[must_use]
    pub const fn start_bit(&self) -> u16 {
        self.start_bit
    }

    /// Returns the number of encoded bits.
    #[must_use]
    pub const fn bit_length(&self) -> u8 {
        self.bit_length
    }

    /// Returns named raw values; unlisted values are not necessarily invalid.
    #[must_use]
    pub fn labels(&self) -> &BTreeMap<u64, String> {
        &self.labels
    }

    /// Returns the legacy DBC unit; ARXML conversion units belong to `conversion`.
    #[must_use]
    pub fn unit(&self) -> &str {
        &self.unit
    }

    /// Returns the optional imported exact conversion to an engineering value.
    #[must_use]
    pub fn conversion(&self) -> Option<&LinearConversion> {
        self.conversion.as_ref()
    }

    fn decode(&self, payload: &[u8]) -> DecodedSignalSample {
        let raw_value = extract_intel_unsigned(payload, self.start_bit, self.bit_length);
        let mut warnings = Vec::new();
        if raw_value < self.declared_minimum || raw_value > self.declared_maximum {
            warnings.push(SignalValidationWarning::OutsideDeclaredRange {
                signal_name: self.name.clone(),
                raw_value,
                minimum: self.declared_minimum,
                maximum: self.declared_maximum,
            });
        }

        DecodedSignalSample {
            signal_name: self.name.clone(),
            raw_value,
            enum_label: self.labels.get(&raw_value).cloned(),
            unit: self.unit.clone(),
            physical_value: self.conversion.as_ref().map(|c| c.apply(raw_value)),
            warnings,
        }
    }

    fn can_represent(&self, raw_value: u64) -> bool {
        self.bit_length == 64 || raw_value < (1_u64 << self.bit_length)
    }
}

/// Passive outcome from applying a definition bundle to one immutable frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameDecodeOutcome {
    /// No message definition matches the frame's complete supported identity.
    NoMatchingMessage,
    /// The numeric standard identifier belongs to the profile, but the frame
    /// form differs from the required Classic-data form.
    Rejected {
        /// The matching profile message.
        message_name: String,
        /// The structural reason no signal samples were derived.
        reason: StructuralRejection,
    },
    /// All declared fields decoded from the raw payload.
    Decoded(DecodedMessage),
}

impl FrameDecodeOutcome {
    /// Returns the structural rejection, whether it was a frame-form or
    /// exact-payload-length mismatch.
    #[must_use]
    pub const fn structural_rejection(&self) -> Option<&StructuralRejection> {
        match self {
            Self::Rejected { reason, .. } => Some(reason),
            Self::NoMatchingMessage | Self::Decoded(_) => None,
        }
    }
}

/// Why a matching standard message did not yield samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructuralRejection {
    /// The definition expects Classic CAN data but another valid frame form
    /// with the same standard numeric identifier was observed.
    WrongFrameForm {
        /// The supported message form required by the imported definition.
        expected: CanFrameForm,
        /// The raw frame form actually observed.
        actual: CanFrameForm,
    },
    /// The definition expects one exact Classic CAN payload length.
    WrongPayloadLength {
        /// Required payload length in bytes.
        expected: u8,
        /// Payload length in the immutable raw frame.
        actual: usize,
    },
}

/// A decoded message and all of its raw-linked signal samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedMessage {
    message_name: String,
    samples: Vec<DecodedSignalSample>,
}

impl DecodedMessage {
    /// Returns the matching imported message name.
    #[must_use]
    pub fn message_name(&self) -> &str {
        &self.message_name
    }

    /// Returns decoded samples in definition declaration order.
    #[must_use]
    pub fn samples(&self) -> &[DecodedSignalSample] {
        &self.samples
    }
}

/// One interpreted signal value that still originates in immutable raw bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedSignalSample {
    signal_name: String,
    raw_value: u64,
    enum_label: Option<String>,
    unit: String,
    physical_value: Option<ExactPhysicalValue>,
    warnings: Vec<SignalValidationWarning>,
}

impl DecodedSignalSample {
    /// Returns the matching imported signal name.
    #[must_use]
    pub fn signal_name(&self) -> &str {
        &self.signal_name
    }

    /// Returns the unsigned, identity-scaled raw value.
    #[must_use]
    pub const fn raw_value(&self) -> u64 {
        self.raw_value
    }

    /// Returns the optional imported value-table label for this raw value.
    #[must_use]
    pub fn enum_label(&self) -> Option<&str> {
        self.enum_label.as_deref()
    }

    /// Returns the legacy DBC unit; ARXML conversion units belong to `physical_value`.
    #[must_use]
    pub fn unit(&self) -> &str {
        &self.unit
    }

    /// Returns an exact converted interpretation when a conversion is defined.
    #[must_use]
    pub fn physical_value(&self) -> Option<&ExactPhysicalValue> {
        self.physical_value.as_ref()
    }

    /// Returns visible display/validation warnings. Warnings do not prevent
    /// decoding and do not change raw bytes or ECU behavior.
    #[must_use]
    pub fn warnings(&self) -> &[SignalValidationWarning] {
        &self.warnings
    }
}

/// A display validation result from decoding a structurally valid signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalValidationWarning {
    /// The identity-scaled raw value lies outside the imported declared range.
    OutsideDeclaredRange {
        /// The signal for which the warning was generated.
        signal_name: String,
        /// The value extracted from immutable raw bytes.
        raw_value: u64,
        /// Declared inclusive lower bound.
        minimum: u64,
        /// Declared inclusive upper bound.
        maximum: u64,
    },
}

/// Imports the intentionally tiny Cansim DBC profile.
///
/// Unsupported syntax fails as a whole with its source line. In particular,
/// this does not silently accept Motorola/signed/multiplexed fields, scaling,
/// extended identifiers, CAN FD definitions, or vendor attributes.
pub fn import_dbc(source: &str) -> Result<DefinitionBundle, DbcImportError> {
    let mut messages = Vec::new();
    let mut current_message = None;

    for (line_index, source_line) in source.lines().enumerate() {
        let line = line_index + 1;
        let record = source_line.trim();
        if record.is_empty() || record.starts_with("//") {
            continue;
        }

        if let Some(value) = record.strip_prefix("VERSION") {
            parse_quoted_only(value.trim()).map_err(|reason| DbcImportError { line, reason })?;
            continue;
        }
        if let Some(nodes) = record.strip_prefix("BU_:") {
            for node in nodes.split_whitespace() {
                require_identifier(node).map_err(|reason| DbcImportError { line, reason })?;
            }
            continue;
        }
        if let Some(message) = record.strip_prefix("BO_ ") {
            let parsed =
                parse_message(message).map_err(|reason| DbcImportError { line, reason })?;
            if messages
                .iter()
                .any(|existing: &MessageDefinition| existing.identifier == parsed.identifier)
            {
                return Err(DbcImportError {
                    line,
                    reason: format!("duplicate standard identifier {}", parsed.identifier),
                });
            }
            if messages
                .iter()
                .any(|existing: &MessageDefinition| existing.name == parsed.name)
            {
                return Err(DbcImportError {
                    line,
                    reason: format!("duplicate message name {}", parsed.name),
                });
            }
            messages.push(parsed);
            current_message = Some(messages.len() - 1);
            continue;
        }
        if let Some(signal) = record.strip_prefix("SG_ ") {
            let Some(message_index) = current_message else {
                return Err(DbcImportError {
                    line,
                    reason: "SG_ must follow a BO_ message declaration".to_owned(),
                });
            };
            let message = messages
                .get_mut(message_index)
                .expect("current message index is created from messages");
            let parsed = parse_signal(signal, message.payload_length)
                .map_err(|reason| DbcImportError { line, reason })?;
            if message
                .signals
                .iter()
                .any(|existing| existing.name == parsed.name)
            {
                return Err(DbcImportError {
                    line,
                    reason: format!("duplicate signal name {}", parsed.name),
                });
            }
            if message
                .signals
                .iter()
                .any(|existing| fields_overlap(existing, &parsed))
            {
                return Err(DbcImportError {
                    line,
                    reason: "overlapping signals require unsupported multiplexing semantics"
                        .to_owned(),
                });
            }
            message.signals.push(parsed);
            continue;
        }
        if let Some(values) = record.strip_prefix("VAL_ ") {
            parse_value_table(values, &mut messages)
                .map_err(|reason| DbcImportError { line, reason })?;
            continue;
        }

        return Err(DbcImportError {
            line,
            reason: "unsupported DBC record in the Cansim v0 profile".to_owned(),
        });
    }

    if messages.is_empty() {
        return Err(DbcImportError {
            line: 1,
            reason: "profile must declare at least one BO_ message".to_owned(),
        });
    }
    if let Some(message) = messages.iter().find(|message| message.signals.is_empty()) {
        return Err(DbcImportError {
            line: 1,
            reason: format!("message {} has no SG_ declarations", message.name),
        });
    }

    Ok(DefinitionBundle { messages })
}

/// An all-or-nothing import error with the source line that caused it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbcImportError {
    /// One-based source line number.
    pub line: usize,
    /// Concise profile-specific reason.
    pub reason: String,
}

impl fmt::Display for DbcImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "DBC profile line {}: {}", self.line, self.reason)
    }
}

impl Error for DbcImportError {}

fn parse_message(record: &str) -> Result<MessageDefinition, String> {
    let (header, tail) = record
        .split_once(':')
        .ok_or_else(|| "BO_ requires '<id> <name>: <dlc> <sender>'".to_owned())?;
    let mut header_tokens = header.split_whitespace();
    let identifier = parse_standard_identifier(
        header_tokens
            .next()
            .ok_or_else(|| "BO_ is missing a standard identifier".to_owned())?,
    )?;
    let name = header_tokens
        .next()
        .ok_or_else(|| "BO_ is missing a message name".to_owned())?;
    require_identifier(name)?;
    if header_tokens.next().is_some() {
        return Err("BO_ has unexpected content before ':'".to_owned());
    }

    let mut tail_tokens = tail.split_whitespace();
    let payload_length = parse_payload_length(
        tail_tokens
            .next()
            .ok_or_else(|| "BO_ is missing a Classic CAN DLC".to_owned())?,
    )?;
    let sender = tail_tokens
        .next()
        .ok_or_else(|| "BO_ is missing a sender token".to_owned())?;
    require_identifier(sender)?;
    if tail_tokens.next().is_some() {
        return Err("BO_ has unexpected content after sender".to_owned());
    }

    Ok(MessageDefinition {
        identifier,
        name: name.to_owned(),
        payload_length,
        frame_form: CanFrameForm::ClassicData,
        signals: Vec::new(),
    })
}

fn parse_signal(record: &str, payload_length: u8) -> Result<SignalDefinition, String> {
    let (name, definition) = record
        .split_once(':')
        .ok_or_else(|| "SG_ requires '<name>: <field definition>'".to_owned())?;
    let name = name.trim();
    require_identifier(name)?;

    let (bit_layout, after_layout) = definition
        .trim()
        .split_once("@1+")
        .ok_or_else(|| "only unsigned Intel fields written as @1+ are supported".to_owned())?;
    let (start, length) = bit_layout
        .trim()
        .split_once('|')
        .ok_or_else(|| "signal layout must use '<start>|<length>'".to_owned())?;
    let start_bit = parse_u8(start.trim(), "signal start bit")?;
    let bit_length = parse_u8(length.trim(), "signal bit length")?;
    if bit_length == 0 || bit_length > 64 {
        return Err("signal bit length must be within 1..=64".to_owned());
    }
    let end_bit = usize::from(start_bit) + usize::from(bit_length);
    if end_bit > usize::from(payload_length) * 8 {
        return Err("signal layout exceeds the declared Classic CAN payload".to_owned());
    }

    let after_layout = after_layout.trim_start();
    let after_scale = after_layout
        .strip_prefix("(1,0)")
        .ok_or_else(|| "only identity scaling (1,0) is supported".to_owned())?
        .trim_start();
    let range_end = after_scale
        .find(']')
        .ok_or_else(|| "signal must declare a '[minimum|maximum]' range".to_owned())?;
    let range = after_scale
        .strip_prefix('[')
        .ok_or_else(|| "signal range must begin with '['".to_owned())?[..range_end - 1]
        .split_once('|')
        .ok_or_else(|| "signal range must use '<minimum>|<maximum>'".to_owned())?;
    let declared_minimum = parse_u64(range.0.trim(), "declared signal minimum")?;
    let declared_maximum = parse_u64(range.1.trim(), "declared signal maximum")?;
    if declared_minimum > declared_maximum {
        return Err("declared signal minimum exceeds maximum".to_owned());
    }
    let after_range = after_scale[range_end + 1..].trim_start();
    let (unit, receiver) = parse_quoted_prefix(after_range)?;
    require_identifier(receiver.trim())?;

    Ok(SignalDefinition {
        name: name.to_owned(),
        start_bit: u16::from(start_bit),
        bit_length,
        declared_minimum,
        declared_maximum,
        unit: unit.to_owned(),
        labels: BTreeMap::new(),
        conversion: None,
    })
}

fn parse_value_table(record: &str, messages: &mut [MessageDefinition]) -> Result<(), String> {
    let record = record
        .trim()
        .strip_suffix(';')
        .ok_or_else(|| "VAL_ must end with ';'".to_owned())?;
    let tokens = tokenize(record)?;
    if tokens.len() < 4 || (tokens.len() - 2) % 2 != 0 {
        return Err("VAL_ requires '<id> <signal> <value> <label>' pairs".to_owned());
    }
    let identifier = parse_standard_identifier(&tokens[0])?;
    let message = messages
        .iter_mut()
        .find(|message| message.identifier == identifier)
        .ok_or_else(|| format!("VAL_ references unknown message identifier {identifier}"))?;
    let signal = message
        .signals
        .iter_mut()
        .find(|signal| signal.name == tokens[1])
        .ok_or_else(|| format!("VAL_ references unknown signal {}", tokens[1]))?;

    for pair in tokens[2..].chunks_exact(2) {
        let raw_value = parse_u64(&pair[0], "VAL_ raw value")?;
        if !signal.can_represent(raw_value) {
            return Err(format!(
                "VAL_ raw value {raw_value} cannot fit {}'s {}-bit field",
                signal.name, signal.bit_length
            ));
        }
        if raw_value < signal.declared_minimum || raw_value > signal.declared_maximum {
            return Err(format!(
                "VAL_ raw value {raw_value} lies outside {}'s declared range {}..={}",
                signal.name, signal.declared_minimum, signal.declared_maximum
            ));
        }
        if signal.labels.contains_key(&raw_value) {
            return Err(format!(
                "VAL_ duplicates raw value {raw_value} for {}",
                signal.name
            ));
        }
        signal.labels.insert(raw_value, pair[1].clone());
    }

    Ok(())
}

fn parse_standard_identifier(value: &str) -> Result<u32, String> {
    let identifier = parse_u64(value, "standard identifier")?;
    if identifier > 0x7ff {
        return Err("only standard identifiers 0..=2047 are supported".to_owned());
    }
    u32::try_from(identifier).map_err(|_| "standard identifier is out of range".to_owned())
}

fn parse_payload_length(value: &str) -> Result<u8, String> {
    let length = parse_u8(value, "Classic CAN DLC")?;
    if length > 8 {
        return Err("only Classic CAN DLC values 0..=8 are supported".to_owned());
    }
    Ok(length)
}

fn parse_u8(value: &str, field: &str) -> Result<u8, String> {
    value
        .parse()
        .map_err(|_| format!("{field} must be an unsigned decimal integer"))
}

fn parse_u64(value: &str, field: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("{field} must be an unsigned decimal integer"))
}

fn require_identifier(value: &str) -> Result<(), String> {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return Err("identifier must not be empty".to_owned());
    };
    if !(first.is_ascii_alphabetic() || first == '_')
        || !characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        return Err(format!("unsupported identifier '{value}'"));
    }
    Ok(())
}

fn parse_quoted_only(value: &str) -> Result<(), String> {
    let (quoted, remaining) = parse_quoted_prefix(value)?;
    if !remaining.trim().is_empty() {
        return Err("VERSION has unexpected content after quoted text".to_owned());
    }
    let _ = quoted;
    Ok(())
}

fn parse_quoted_prefix(value: &str) -> Result<(&str, &str), String> {
    let value = value.trim_start();
    let quoted = value
        .strip_prefix('"')
        .ok_or_else(|| "expected quoted text".to_owned())?;
    let end = quoted
        .find('"')
        .ok_or_else(|| "unterminated quoted text".to_owned())?;
    Ok((&quoted[..end], &quoted[end + 1..]))
}

fn tokenize(value: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut rest = value.trim();
    while !rest.is_empty() {
        if let Some(quoted) = rest.strip_prefix('"') {
            let end = quoted
                .find('"')
                .ok_or_else(|| "unterminated quoted text".to_owned())?;
            tokens.push(quoted[..end].to_owned());
            rest = quoted[end + 1..].trim_start();
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            tokens.push(rest[..end].to_owned());
            rest = rest[end..].trim_start();
        }
    }
    Ok(tokens)
}

fn fields_overlap(first: &SignalDefinition, second: &SignalDefinition) -> bool {
    let first_start = usize::from(first.start_bit);
    let first_end = first_start + usize::from(first.bit_length);
    let second_start = usize::from(second.start_bit);
    let second_end = second_start + usize::from(second.bit_length);
    first_start < second_end && second_start < first_end
}

fn extract_intel_unsigned(payload: &[u8], start_bit: u16, bit_length: u8) -> u64 {
    let mut value = 0_u64;
    for offset in 0..usize::from(bit_length) {
        let bit_index = usize::from(start_bit) + offset;
        let source = (payload[bit_index / 8] >> (bit_index % 8)) & 1;
        value |= u64::from(source) << offset;
    }
    value
}

pub mod arxml;
