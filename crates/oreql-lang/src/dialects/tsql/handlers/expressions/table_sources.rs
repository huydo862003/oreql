use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `CHANGETABLE(CHANGES table_ref, version)`
#[inline]
pub fn parse_tsql_changetable(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // CHANGETABLE
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  TsqlDialect::parse_identifier(context); // CHANGES | VERSION
  TsqlDialect::parse_name_reference(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
    TsqlDialect::parse_expression(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse T-SQL `OPENROWSET(BULK file, ...)`
#[inline]
pub fn parse_tsql_openrowset(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // OPENROWSET
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordBulk) {
    TsqlDialect::parse_expression(context);
    while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      TsqlDialect::parse_expression(context);
    }
  } else {
    while !matches!(
      context.next_significant_kind::<TsqlDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      TsqlDialect::parse_expression(context);
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse T-SQL `PREDICT(MODEL = expr, DATA = table_ref [AS alias])`
#[inline]
pub fn parse_tsql_predict(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // PREDICT
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  loop {
    let kind = context.next_significant_kind::<TsqlDialect>();
    if matches!(
      kind,
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      break;
    }
    if kind.is_keyword_group() || kind == OreqlSyntaxKind::Identifier {
      context.eat_next_significant_token::<TsqlDialect>(); // MODEL | DATA | RUNTIME
    }
    context.expect::<TsqlDialect>(
      OreqlSyntaxKind::Eq,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: "=" },
    );
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Parameter) {
      TsqlDialect::parse_expression(context);
    } else {
      TsqlDialect::parse_name_reference(context);
      if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAs) {
        TsqlDialect::parse_identifier(context);
      }
    }
    if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}
