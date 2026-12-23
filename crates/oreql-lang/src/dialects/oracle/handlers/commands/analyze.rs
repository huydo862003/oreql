use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `ANALYZE TABLE table COMPUTE STATISTICS` (wired via statement dispatch)
#[inline]
pub fn parse_oracle_analyze(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ANALYZE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTable);
  OracleDialect::parse_name_reference(context);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordCompute);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordStatistics);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AnalyzeStatement);
}
