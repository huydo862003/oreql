use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// Shared helper for T-SQL `ENABLE|DISABLE TRIGGER ... ON ...`
#[inline]
pub(super) fn parse_tsql_enable_or_disable(
  context: &mut ParserContext<'_>,
  node_kind: OreqlSyntaxKind,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // ENABLE | DISABLE
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordTrigger,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "TRIGGER",
    },
  );
  if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
    TsqlDialect::parse_name_reference(context);
    while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      TsqlDialect::parse_name_reference(context);
    }
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordOn,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
    TsqlDialect::parse_identifier(context); // SERVER
  } else if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordDatabase) {
    TsqlDialect::parse_name_reference(context);
  }
  context.builder.finish_node(node_kind);
}

/// [Dispatch handler] Parse T-SQL `ENABLE TRIGGER ... ON ...`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_enable_statement(context: &mut ParserContext<'_>) {
  parse_tsql_enable_or_disable(
    context,
    OreqlSyntaxKind::EnableStatement,
  );
}
