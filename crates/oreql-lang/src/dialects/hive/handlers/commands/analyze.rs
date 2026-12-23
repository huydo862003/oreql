use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse Hive `ANALYZE TABLE t [PARTITION (...)] COMPUTE STATISTICS [FOR COLUMNS col, ...]`
pub fn parse_analyze_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(KeywordAnalyze));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ANALYZE
  context.eat_if::<HiveDialect>(KeywordTable); // TABLE
  HiveDialect::parse_name_reference(context);
  if context.is_at_significant_kind::<HiveDialect>(KeywordPartition) {
    super::super::parse_partition_spec(context);
  }
  context.eat_if::<HiveDialect>(KeywordCompute); // COMPUTE
  context.eat_if::<HiveDialect>(KeywordStatistics); // STATISTICS
  if context.eat_if::<HiveDialect>(KeywordFor) {
    // Accept both COLUMN (singular) and COLUMNS (plural)
    if context.is_at_significant_kind::<HiveDialect>(KeywordColumn)
      || context.is_at_significant_kind::<HiveDialect>(KeywordColumns)
    {
      context.eat_next_significant_token::<HiveDialect>();
    }
    while !matches!(
      context.next_significant_kind::<HiveDialect>(),
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::Eof
    ) {
      HiveDialect::parse_identifier(context);
      if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.builder.finish_node(AnalyzeStatement);
}
