use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `FLASHBACK TABLE table TO BEFORE DROP` (wired via statement dispatch)
#[inline]
pub fn parse_oracle_flashback(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // FLASHBACK
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTable);
  OracleDialect::parse_name_reference(context);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTo);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordBefore);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordDrop);
  context
    .builder
    .finish_node(OreqlSyntaxKind::FlashbackStatement);
}
