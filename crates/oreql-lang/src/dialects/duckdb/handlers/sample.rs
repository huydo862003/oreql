use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// Parse `USING SAMPLE [method(]count ROWS|PERCENT[)]`
pub fn parse_using_sample_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordUsing));
  context.eat_next_significant_token::<DuckdbDialect>(); // USING
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::KeywordSample,
    OreqlDiagnosticKind::ExpectedToken { expected: "SAMPLE" },
  );

  // Optional method: reservoir(50 ROWS) or bernoulli(10 PERCENT) or system(10)
  let next_kind = context.next_significant_kind::<DuckdbDialect>();
  let is_named_method = matches!(
    next_kind,
    OreqlSyntaxKind::KeywordReservoir | OreqlSyntaxKind::KeywordBernoulli
  ) || (matches!(next_kind, OreqlSyntaxKind::Identifier)
    && context.peek_nth_significant_token::<DuckdbDialect>(1).kind == OreqlSyntaxKind::LParen);

  if is_named_method {
    // method name + (count ROWS|PERCENT)
    context.eat_next_significant_token::<DuckdbDialect>(); // method name
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    DuckdbDialect::parse_expression(context);
    // ROWS or PERCENT
    if matches!(
      context.next_significant_kind::<DuckdbDialect>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordPercent
    ) {
      context.eat_next_significant_token::<DuckdbDialect>();
    }
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  } else {
    // Simple: count ROWS|PERCENT
    DuckdbDialect::parse_expression(context);
    if matches!(
      context.next_significant_kind::<DuckdbDialect>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordPercent
    ) {
      context.eat_next_significant_token::<DuckdbDialect>();
    }
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleClause);
}

/// Parse `TABLESAMPLE method(n)` on a table expression
pub fn parse_tablesample_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordTablesample)
  );
  context.eat_next_significant_token::<DuckdbDialect>(); // TABLESAMPLE
  // method name
  context.eat_next_significant_token::<DuckdbDialect>();
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  DuckdbDialect::parse_expression(context);
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleClause);
}
