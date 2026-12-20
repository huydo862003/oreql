mod database;
mod function;
mod index;
mod package;
mod procedure;
mod schema;
mod sequence;
mod table;
mod trigger;
mod r#type;
mod view;
pub use table::{
  ColumnConstraintConfig, ColumnConstraintValue, ColumnGeneratedConstraintConfig,
  CreateTableConfig, CreateTableSchemaConfig, KeyConstraintConfig, KeyConstraintFeatures,
  PropertyEqMode, PropertyValueKind, TablePropertyConfig,
};

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse a `CREATE ...` (or dialect `REPLACE ...`) statement by peeking ahead to match in `creatable_objects`
  #[inline]
  pub fn parse_create<D: DialectParser>(&mut self, creatable_objects: &SyntaxDispatchTable) {
    debug_assert!(
      matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
      ),
      "parse_create called on non-CREATE/REPLACE token"
    );

    let mut index = 0usize;
    loop {
      let kind = self.peek_nth_token::<D>(index).kind;
      if kind.is_trivia_group() {
        index += 1;
        continue;
      }
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_statement::<D>();
        return;
      }

      if let Some((entry, _)) = creatable_objects.match_prefix_from::<D>(self, index)
        && let Some(parse_fn) = entry.parse_fn
      {
        parse_fn(self);
        return;
      }

      index += 1;
    }
  }
}
