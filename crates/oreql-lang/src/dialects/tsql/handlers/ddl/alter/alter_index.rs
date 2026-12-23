use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `ALTER INDEX name ON table REBUILD|REORGANIZE|DISABLE [WITH (...)]`
#[inline]
pub fn parse_tsql_alter_index(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // INDEX
  TsqlDialect::parse_identifier(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOn) {
    TsqlDialect::parse_name_reference(context);
  }
  match context.next_significant_kind::<TsqlDialect>() {
    OreqlSyntaxKind::KeywordRebuild => {
      context.builder.start_node();
      context.eat_next_significant_token::<TsqlDialect>(); // REBUILD
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
        context.parse_parenthesized_expression_list::<TsqlDialect>();
      }
      context
        .builder
        .finish_node(OreqlSyntaxKind::TsqlAlterRebuildClause);
    }
    OreqlSyntaxKind::KeywordDisable => {
      context.builder.start_node();
      context.eat_next_significant_token::<TsqlDialect>(); // DISABLE
      context
        .builder
        .finish_node(OreqlSyntaxKind::TsqlAlterIndexDisableClause);
    }
    _ => {
      // ALL or other identifier variants
      context.eat_next_significant_token::<TsqlDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterIndexStatement);
}
