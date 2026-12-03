#![forbid(unsafe_code)]

//! The XML content contract — a technology of `xmip-core-contract`.
//!
//! Two claims, decided 2026-09-07: **well-formedness is a given** and is always
//! checked, and **conformance is a given once a contract is named** — a Receive
//! or Send Location that refers to this contract with a schema bound has every
//! Stream validated against that schema. An unbound contract is the first claim
//! alone.
//!
//! The schema language is the XML Schema subset that [`schema`] documents:
//! element declarations, `sequence`, `all` and `choice` content, occurrence
//! bounds, attributes and the built-in simple types. Nothing outside it is
//! silently accepted — a schema that uses more is refused when it is bound, so
//! an operator learns at configuration time, not from a Stream that passed.
//!
//! **Built with its `declaration` feature alone** the crate is
//! [`declaration`].

#[cfg(feature = "declaration")]
pub mod declaration;

#[cfg(feature = "default")]
pub mod check;
#[cfg(feature = "default")]
pub mod schema;

#[cfg(feature = "default")]
use codec::xml::tree::{Document, Refused};
#[cfg(feature = "default")]
use contract::{
    Contract, ContractDescriptor, ContractError, ContractFactory, ContractId, ValidationIssue,
    ValidationResult,
};
#[cfg(feature = "default")]
use schema::Schema;
#[cfg(feature = "default")]
use stream::Stream;
#[cfg(feature = "default")]
use xcore::settings::Settings;

/// The XML contract, bare or bound to a schema.
#[cfg(feature = "default")]
pub struct XmlSchema {
    descriptor: ContractDescriptor,
    schema: Option<Schema>,
}

#[cfg(feature = "default")]
impl XmlSchema {
    /// Well-formedness only.
    #[must_use]
    pub fn new() -> Self {
        Self {
            descriptor: descriptor("xml-schema"),
            schema: None,
        }
    }

    /// Well-formedness and conformance to the XML Schema document `text`.
    ///
    /// # Errors
    /// The schema must be well-formed, rooted at `xs:schema`, and within the
    /// subset [`schema`] documents.
    pub fn with_schema(text: &str) -> Result<Self, ContractError> {
        let schema = Schema::parse(text)?;
        let name = schema.target_namespace().unwrap_or("bound").to_string();
        Ok(Self {
            descriptor: descriptor(&format!("xml-schema:{name}")),
            schema: Some(schema),
        })
    }

    /// Whether a schema is bound.
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.schema.is_some()
    }
}

#[cfg(feature = "default")]
impl Default for XmlSchema {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "default")]
fn descriptor(id: &str) -> ContractDescriptor {
    ContractDescriptor {
        id: ContractId(id.to_string()),
        version: "1".to_string(),
        representation: "application/xml".to_string(),
    }
}

#[cfg(feature = "default")]
impl Contract for XmlSchema {
    fn descriptor(&self) -> &ContractDescriptor {
        &self.descriptor
    }

    fn identify(&self, stream: &Stream) -> Result<bool, ContractError> {
        if stream.media_type().is_some_and(is_xml_media_type) {
            return Ok(true);
        }
        let first = stream
            .load()?
            .iter()
            .copied()
            .find(|byte| !byte.is_ascii_whitespace());
        Ok(first == Some(b'<'))
    }

    /// Bare, the Stream is held well-formed a piece at a time and nothing
    /// of it is kept (`codec::xml::well_formed`), so it holds in bounded
    /// memory however large the Stream (open problem 50, 2026-12-02); bound,
    /// the document is read whole into the tree the schema's checks walk.
    fn validate(&self, stream: &Stream) -> Result<ValidationResult, ContractError> {
        let Some(schema) = &self.schema else {
            return well_formed(stream);
        };
        let text = match contract::text(stream)? {
            Ok(text) => text,
            Err(error) => return Ok(malformed(&format!("not UTF-8 text: {error}"), None)),
        };
        let document = match Document::parse(text) {
            Ok(document) => document,
            Err(error) => {
                let (line, column) = codec::place::line_and_column(text, error.at);
                return Ok(not_well_formed(&error, line, column));
            }
        };
        Ok(ValidationResult::of(check::check(
            schema,
            document.root_element(),
        )))
    }
}

/// The bytes a bare validation reads a Stream in.
#[cfg(feature = "default")]
const PIECE: usize = 64 * 1024;

/// `stream` held well-formed a piece at a time and never whole; where it is
/// not, its one issue, placed by reading it again up to where it stopped.
#[cfg(feature = "default")]
fn well_formed(stream: &Stream) -> Result<ValidationResult, ContractError> {
    let unread = contract::unread;
    let reading = std::io::BufReader::with_capacity(PIECE, stream.reader().map_err(unread)?);
    let Err(refused) = codec::xml::well_formed(reading).map_err(unread)? else {
        return Ok(ValidationResult::of(Vec::new()));
    };
    let again = stream.reader().map_err(unread)?;
    let (line, column) = codec::place::line_and_column_read(again, refused.at).map_err(unread)?;
    Ok(not_well_formed(&refused, line, column))
}

/// The issue of a document that is not well-formed, at `line` and `column`.
#[cfg(feature = "default")]
fn not_well_formed(refused: &Refused, line: usize, column: usize) -> ValidationResult {
    malformed(
        &format!("not well-formed XML: {refused}"),
        Some(format!("line {line} column {column}")),
    )
}

#[cfg(feature = "default")]
fn is_xml_media_type(media_type: &str) -> bool {
    let essence = media_type.split(';').next().unwrap_or("").trim();
    essence.eq_ignore_ascii_case("application/xml")
        || essence.eq_ignore_ascii_case("text/xml")
        || essence.ends_with("+xml")
}

#[cfg(feature = "default")]
fn malformed(message: &str, path: Option<String>) -> ValidationResult {
    ValidationResult::of(vec![ValidationIssue::new("malformed", message, path)])
}

/// Loads the contract a Location names: an empty reference is the bare
/// contract, anything else is the path of a schema file.
#[cfg(feature = "default")]
pub struct XmlSchemaFactory;

#[cfg(feature = "default")]
impl ContractFactory for XmlSchemaFactory {
    fn technology(&self) -> &'static str {
        declaration::NAME
    }

    fn settings(&self) -> &'static Settings {
        declaration::SETTINGS
    }

    fn load(&self, reference: &str) -> Result<Box<dyn Contract>, ContractError> {
        if reference.trim().is_empty() {
            return Ok(Box::new(XmlSchema::new()));
        }
        let text = std::fs::read_to_string(reference).map_err(|error| ContractError {
            message: format!("cannot read schema {reference}: {error}"),
        })?;
        Ok(Box::new(XmlSchema::with_schema(&text)?))
    }
}

// Declared here and not in `tests`: a path from an inline module passes
// through a directory named for it that does not exist, which Windows
// forgives and Linux does not.
#[cfg(feature = "default")]
#[cfg(test)]
#[path = "../tests/measured/order.rs"]
mod order;

#[cfg(test)]
mod tests {
    use super::*;
    use contract::fixture::stream_as as stream;

    use crate::order::ORDER;

    #[test]
    fn bare_contract_holds_well_formed_xml_only() {
        let bare = XmlSchema::new();
        let held = bare
            .validate(&stream("<a><b/>text</a>", None))
            .expect("validates");
        assert!(held.valid);
        let broken = bare
            .validate(&stream("<a><b></a>", None))
            .expect("validates");
        assert_eq!(broken.issues[0].code, "malformed");
        assert!(
            broken.issues[0]
                .path
                .as_deref()
                .is_some_and(|p| p.starts_with("line 1"))
        );
    }

    #[test]
    fn bare_contract_refuses_what_the_tree_refuses_placed_by_its_line_and_column() {
        let bare = XmlSchema::new();
        let held = bare
            .validate(&stream("<a>\n  <p:b/>\n</a>", None))
            .expect("validates");
        let issue = &held.issues[0];
        assert_eq!(issue.code, "malformed");
        assert!(
            issue
                .message
                .contains("the prefix 'p' is bound to no namespace at byte 6"),
            "{}",
            issue.message
        );
        assert_eq!(issue.path.as_deref(), Some("line 2 column 3"));
        let declared = "<a xmlns:p='urn:p'>\n  <p:b/>\n</a>";
        assert!(
            bare.validate(&stream(declared, None))
                .expect("validates")
                .valid
        );
    }

    #[test]
    fn bound_contract_holds_a_conforming_order() {
        let bound = XmlSchema::with_schema(ORDER).expect("a schema");
        assert_eq!(bound.descriptor().id.0, "xml-schema:urn:example:order");
        let text = r#"<order xmlns="urn:example:order" currency="SEK">
  <id>A1</id><line><sku>X</sku><qty>2</qty></line><line><sku>Y</sku><qty>1</qty></line>
</order>"#;
        let held = bound.validate(&stream(text, None)).expect("validates");
        assert!(held.valid, "issues: {:?}", held.issues);
    }

    #[test]
    fn bound_contract_names_every_departure_with_its_path() {
        let bound = XmlSchema::with_schema(ORDER).expect("a schema");
        let text = r"<order><id>A1</id><line><sku>X</sku><qty>0</qty></line><extra/></order>";
        let held = bound.validate(&stream(text, None)).expect("validates");
        assert!(!held.valid);
        let seen: Vec<(String, String)> = held
            .issues
            .iter()
            .map(|i| (i.code.to_string(), i.path.clone().unwrap_or_default()))
            .collect();
        let has = |code: &str, path: &str| seen.iter().any(|(c, p)| c == code && p == path);
        assert!(has("attribute", "/order/@currency"), "{seen:?}");
        assert!(has("value", "/order/line[1]/qty"), "{seen:?}");
        assert!(has("content", "/order/extra"), "{seen:?}");
    }

    #[test]
    fn identifies_by_media_type_or_first_byte() {
        let bare = XmlSchema::new();
        assert!(
            bare.identify(&stream("x", Some("text/xml")))
                .expect("identifies")
        );
        assert!(
            bare.identify(&stream("x", Some("application/soap+xml; charset=utf-8")))
                .expect("identifies")
        );
        assert!(bare.identify(&stream("  <a/>", None)).expect("identifies"));
        assert!(
            !bare
                .identify(&stream("a,b", Some("text/csv")))
                .expect("identifies")
        );
    }

    #[test]
    fn the_factory_loads_bare_and_bound() {
        let factory = XmlSchemaFactory;
        assert_eq!(factory.technology(), "xml-schema");
        assert_eq!(
            factory.load("").expect("bare").descriptor().id.0,
            "xml-schema"
        );
        let dir = file::temporary::Folder::new("xml-schema");
        let file = dir.join("order.xsd");
        std::fs::write(&file, ORDER).expect("write schema");
        let bound = factory
            .load(file.to_str().expect("utf-8 path"))
            .expect("bound");
        assert_eq!(bound.descriptor().id.0, "xml-schema:urn:example:order");
        assert!(
            factory
                .load(dir.join("missing.xsd").to_str().expect("path"))
                .is_err()
        );
    }

    #[test]
    fn xml_schema_declares_its_settings_and_reads_through_them() {
        use declaration::SETTINGS;
        use xcore::settings::Applies;
        assert!(SETTINGS.problems().is_empty(), "{:?}", SETTINGS.problems());
        let given = |name: &str, value: &str| {
            (
                name.to_string(),
                xcore::settings::Given::Text(value.to_string()),
            )
        };
        assert!(XmlSchemaFactory.open(Applies::Both, &[]).is_ok(), "bare");
        let unread = XmlSchemaFactory
            .open(
                Applies::Receive,
                &[given("reference", "/no/such/order.xsd")],
            )
            .err()
            .expect("an unread file is refused");
        assert!(
            unread.message.contains("/no/such/order.xsd"),
            "{}",
            unread.message
        );
        let refused = XmlSchemaFactory
            .open(Applies::Send, &[given("unheard_of", "x")])
            .err()
            .expect("an unknown setting is refused");
        assert!(
            refused.message.contains("unheard_of"),
            "{}",
            refused.message
        );
    }
}
