//! Dispatch-table handler methods for `CREATE TABLE`
//!
//! All parsers in this submodule are non-backbone leaf handlers wired into [`DialectParserConfig`](crate::base_dialect::DialectParserConfig) dispatch tables (`SyntaxDispatchTable` / `TrieMap`) rather than exposed on [`DialectParser`](crate::base_dialect::DialectParser)

mod as_clause;
mod column_constraint;
mod property;
mod table_constraint;
pub use column_constraint::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
};
pub use property::{PropertyEqMode, PropertyValueKind, TablePropertyConfig};
pub use table_constraint::{KeyConstraintConfig, KeyConstraintFeatures};
