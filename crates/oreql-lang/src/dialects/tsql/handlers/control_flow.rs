use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use super::ddl::parse_tsql_with_clause;

/// Parse T-SQL `BEGIN TRY ... END TRY BEGIN CATCH ... END CATCH`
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

/// Parse T-SQL `BEGIN [TRAN[SACTION] | DISTRIBUTED TRAN | DIALOG ... | stmt ... END]`
#[inline]
pub fn parse_tsql_begin_statement(context: &mut ParserContext<'_>) {
  let second = context.peek_nth_significant_token::<TsqlDialect>(1).kind;
  if second == OreqlSyntaxKind::KeywordTransaction {
    context.parse_begin::<TsqlDialect>();
    return;
  }
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // BEGIN
  if second == OreqlSyntaxKind::KeywordDialog {
    context.eat_next_significant_token::<TsqlDialect>(); // DIALOG
    context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordConversation);
    TsqlDialect::parse_expression(context); // handle
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordFrom) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordService);
      TsqlDialect::parse_expression(context);
    }
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordTo) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordService);
      TsqlDialect::parse_expression(context);
    }
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOn) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordContract);
      TsqlDialect::parse_expression(context);
    }
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
      parse_tsql_with_clause(context);
    }
    context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
    return;
  }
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
  context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
}

/// Parse T-SQL `IF cond stmt [ELSE stmt]`
#[inline]
pub fn parse_tsql_if_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // IF
  TsqlDialect::parse_expression(context);
  TsqlDialect::parse_statement(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordElse) {
    TsqlDialect::parse_statement(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::IfStatement);
}

/// Parse T-SQL `RETURN [expr]` statement
#[inline]
pub fn parse_tsql_return_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // RETURN
  if !context.is_at_statement_end::<TsqlDialect>() {
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReturnStatement);
}
