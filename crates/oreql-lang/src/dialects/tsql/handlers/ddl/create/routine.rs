use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse T-SQL `WITH RECOMPILE | SCHEMABINDING | ENCRYPTION ...`
/// on procedures/functions (wired via create procedure/function dispatch tables)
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

/// [Dispatch handler] Parse T-SQL `AS BEGIN ... END` or `AS RETURN (...)` or `AS stmt`
/// on procedures/functions (wired via create procedure/function dispatch tables)
#[inline]
pub fn parse_tsql_routine_as(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // AS
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordBegin) {
    context.eat_next_significant_token::<TsqlDialect>(); // BEGIN
    // Optional ATOMIC WITH (...) block (natively compiled procedures)
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordAtomic) {
      context.eat_next_significant_token::<TsqlDialect>(); // ATOMIC
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith)
        && context.eat_if::<TsqlDialect>(OreqlSyntaxKind::LParen) {
          let mut depth = 1usize;
          while depth > 0
            && !matches!(
              context.next_significant_kind::<TsqlDialect>(),
              OreqlSyntaxKind::Eof
            )
          {
            let kind = context.next_significant_kind::<TsqlDialect>();
            if kind == OreqlSyntaxKind::LParen {
              depth += 1;
            } else if kind == OreqlSyntaxKind::RParen {
              depth -= 1;
            }
            context.eat_next_significant_token::<TsqlDialect>();
          }
        }
    }
    loop {
      let next = context.next_significant_kind::<TsqlDialect>();
      if matches!(
        next,
        OreqlSyntaxKind::KeywordEnd
          | OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        break;
      }
      if next == OreqlSyntaxKind::Semicolon {
        context.eat_next_significant_token::<TsqlDialect>();
        continue;
      }
      TsqlDialect::parse_statement(context);
    }
    context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordEnd);
  } else if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordExternal) {
    // CLR binding: EXTERNAL NAME assembly.class.method
    context.eat_next_significant_token::<TsqlDialect>(); // EXTERNAL
    while !matches!(
      context.next_significant_kind::<TsqlDialect>(),
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter | OreqlSyntaxKind::Eof
    ) {
      context.eat_next_significant_token::<TsqlDialect>();
    }
  } else if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith)
    && context.peek_nth_significant_token::<TsqlDialect>(1).kind == OreqlSyntaxKind::Identifier
  {
    // WITH RESULT SETS ((...)): result set metadata descriptor (no actual body)
    context.eat_next_significant_token::<TsqlDialect>(); // WITH
    context.eat_next_significant_token::<TsqlDialect>(); // RESULT (identifier)
    while !matches!(
      context.next_significant_kind::<TsqlDialect>(),
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter | OreqlSyntaxKind::Eof
    ) {
      context.eat_next_significant_token::<TsqlDialect>();
    }
  } else {
    TsqlDialect::parse_statement(context);
  }
}
