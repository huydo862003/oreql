mod delete;
mod insert;
mod merge;
mod query;
mod select;
mod set_operations;
mod update;
pub use delete::DeleteConfig;
pub use insert::InsertConfig;
pub use merge::MergeConfig;
pub use select::{FromTablesConfig, SelectConfig, SelectItemConfig, WithClauseConfig};
pub use update::UpdateConfig;

use crate::base_dialect::DialectParser;
use crate::types::SyntaxDispatchTable;

#[derive(Clone, Copy)]
pub struct DmlQueryConfig<'a> {
  pub set_operation_modifiers: &'a SyntaxDispatchTable,
  pub set_operation_post_clauses: &'a SyntaxDispatchTable,
}

impl DmlQueryConfig<'static> {
  /// Construct a `DmlQueryConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      set_operation_modifiers: &config.set_operation_modifiers,
      set_operation_post_clauses: &config.set_operation_post_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct WithStatementConfig<'a> {
  pub select: SelectConfig<'a>,
  pub query: DmlQueryConfig<'a>,
  pub insert: InsertConfig<'a>,
  pub update: UpdateConfig<'a>,
  pub delete: DeleteConfig<'a>,
  pub merge: MergeConfig<'a>,
}

impl WithStatementConfig<'static> {
  /// Construct a `WithStatementConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    Self {
      select: SelectConfig::from_dialect::<D>(),
      query: DmlQueryConfig::from_dialect::<D>(),
      insert: InsertConfig::from_dialect::<D>(),
      update: UpdateConfig::from_dialect::<D>(),
      delete: DeleteConfig::from_dialect::<D>(),
      merge: MergeConfig::from_dialect::<D>(),
    }
  }
}
