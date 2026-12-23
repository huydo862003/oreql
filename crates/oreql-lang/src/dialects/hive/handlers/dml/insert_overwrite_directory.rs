use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Backbone hook] Parse `INSERT OVERWRITE DIRECTORY '/path' [ROW FORMAT ...] SELECT ...`
/// (called from `HiveDialect::parse_insert`)
pub fn parse_insert_overwrite_directory(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInsert));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // INSERT
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordOverwrite);
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordDirectory);
  HiveDialect::parse_expression(context); // path string
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordRowFormat) {
    super::super::parse_row_format_property(context);
  }
  HiveDialect::parse_dml_query_statement(context); // SELECT ...
  context
    .builder
    .finish_node(OreqlSyntaxKind::InsertOverwriteDirectoryStatement);
}
