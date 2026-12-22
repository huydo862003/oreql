use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `BEGIN TRY ... END TRY BEGIN CATCH ... END CATCH`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_begin_try_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // BEGIN
  context.eat_next_significant_token::<TsqlDialect>(); // TRY
  while !matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Eof
  ) {
    TsqlDialect::parse_statement(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordEnd,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "END" },
  );
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordTry,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TRY" },
  );
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordBegin,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "BEGIN" },
  );
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordCatch,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "CATCH" },
  );
  while !matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Eof
  ) {
    TsqlDialect::parse_statement(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordEnd,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "END" },
  );
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordCatch,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "CATCH" },
  );
  context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
}
