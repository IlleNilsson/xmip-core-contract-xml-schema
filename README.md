# xmip-core-contract-xml-schema

The XML content contract, a technology of
[xmip-core-contract](https://github.com/IlleNilsson/xmip-core-contract).

Two claims. **Well-formedness is a given**: every Stream this contract sees is
read by the estate's one XML reader (`codec::xml::tree`), and a Stream that is
not XML fails with the line and column.
**Conformance is a given once the contract is named**: a Receive or Send Location
that refers to this contract with a schema bound has every Stream validated
against that schema, and each departure is reported with the XPath of where it
happened and what refused it.

The claims are this crate's when it is called, and the System Tests call it.
A node holding a Location's Streams to it is
[decided, not built](../../../../../doc/architecture/estate-map.md#arrival-validation): a node refuses to start a
Location that names a contract until it does.

`src/schema.rs` lists the XML Schema subset supported. A schema outside it is
refused when bound, by name, so the operator learns at configuration time. The
XPath of a departure is spelled only when one is raised, and `xs:date`,
`xs:time` and `xs:dateTime` are read by the estate's one calendar,
`codec::civil`, each field in its range.

## The declaration

What a Location naming this contract is configured with is two `const`s in
its `declaration` module, `src/declaration.rs`, beside the code, which its
`ContractFactory` reads (ADR-0064, amendment 2026-11-26):
`declaration::SETTINGS`, `reference`, the path of the XML Schema documents
are held to, and `NAME`, `xml-schema`, the name a Validate step's `format`
names it by. Built with its `declaration` feature alone
(`--no-default-features --features declaration`), the crate is those and
nothing more: its code and every crate the code is built on are behind the
default feature. So the library the surfaces load can carry it without the
code, for the language server and the desktop to suggest and check a
Location's contract settings though no node in their process loaded the
technology, once the gathering crate of open problem 48 links it.
`test/Declaration.Test.ps1` in the estate holds that the declaration builds
nothing the contract capability does not.

## Toolchain

`rust-toolchain.toml` pins the toolchain for the whole estate. Do not change it
here.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`IlleNilsson/.github@v1`.
