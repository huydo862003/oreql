use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// Parse T-SQL `CREATE VIEW ... WITH SCHEMABINDING`
#[inline]
pub fn parse_tsql_view_with_clause(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  TsqlDialect::parse_identifier(context);
  while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
    TsqlDialect::parse_identifier(context);
  }
}

/// Parse T-SQL `CREATE TRIGGER ... ON table INSTEAD OF INSERT|UPDATE|DELETE`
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

/// Parse T-SQL `CREATE TRIGGER ... ON target {FOR | AFTER} event1, event2, ...`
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
