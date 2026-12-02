//! Dispatch-table handler methods for `CREATE TABLE`
//!
//! All parsers in this submodule are non-backbone leaf handlers wired into [`DialectParserConfig`](crate::dialects::parse::DialectParserConfig) dispatch tables (`SyntaxDispatchTable` / `TrieMap`) rather than exposed on [`DialectParser`](crate::dialects::parse::DialectParser)

mod as_clause;
mod column_constraint;
mod property;
mod table_constraint;
