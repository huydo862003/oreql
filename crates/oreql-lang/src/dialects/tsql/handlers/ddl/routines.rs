use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// Parse T-SQL `WITH RECOMPILE | SCHEMABINDING | ENCRYPTION ...` on procedures/functions
#[inline]
pub fn parse_tsql_routine_with(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  loop {
    let kind = context.next_significant_kind::<TsqlDialect>();
    if kind.is_keyword_group() || kind == OreqlSyntaxKind::Identifier {
      context.eat_next_significant_token::<TsqlDialect>();
    } else {
      break;
    }
    if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
}

/// Parse T-SQL `AS BEGIN ... END` or `AS RETURN (...)` or `AS stmt` on procedures/functions
#[inline]
pub fn parse_tsql_routine_as(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // AS
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordBegin) {
    context.parse_procedure_begin_end_block::<TsqlDialect>();
  } else {
    TsqlDialect::parse_statement(context);
  }
}

/// T-SQL ALTER COLUMN: bare type change without SET/DROP keywords
pub fn parse_alter_column_action(context: &mut ParserContext<'_>) {
  let config = TsqlDialect::parser_config();
  if config
    .alter_column_actions
    .match_prefix::<TsqlDialect>(context)
    .is_none()
  {
    let next = context.next_significant_kind::<TsqlDialect>();
    if config.data_type_keywords.contains(next) || next == OreqlSyntaxKind::Identifier {
      context.parse_alter_column_bare_type::<TsqlDialect>();
      return;
    }
  }
  context.parse_alter_column_action::<TsqlDialect>(&config.alter_column_actions);
}
