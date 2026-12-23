use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::TsqlDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse T-SQL `CREATE TRIGGER ... ON table INSTEAD OF INSERT|UPDATE|DELETE`
/// (wired via create trigger dispatch table)
#[inline]
pub fn parse_tsql_trigger_instead_of(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // INSTEAD
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordOf,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "OF" },
  );
  loop {
    context.eat_next_significant_token::<TsqlDialect>(); // INSERT | UPDATE | DELETE
    if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
}

/// [Dispatch handler] Parse T-SQL `CREATE TRIGGER ... ON target {FOR | AFTER} event1, event2, ...`
/// (wired via create trigger dispatch table)
#[inline]
pub fn parse_tsql_trigger_events(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // FOR | AFTER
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
