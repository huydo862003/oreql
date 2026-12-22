use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::BigqueryDialect;

/// [Dispatch handler] Parse BigQuery `WITH DIFFERENTIAL_PRIVACY OPTIONS (...) agg FROM t`
///
/// Handles the SELECT clause modifier that enables differential privacy aggregation
pub fn parse_bigquery_differential_privacy(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<BigqueryDialect>(); // WITH
  context.eat_next_significant_token::<BigqueryDialect>(); // DIFFERENTIAL_PRIVACY
  if context.is_at_significant_kind::<BigqueryDialect>(OreqlSyntaxKind::KeywordOptions) {
    context.eat_next_significant_token::<BigqueryDialect>(); // OPTIONS
    if context.is_at_significant_kind::<BigqueryDialect>(OreqlSyntaxKind::LParen) {
      BigqueryDialect::parse_atom(context); // (key=val, ...)
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DifferentialPrivacyClause);
}

/// BigQuery `WITH(var AS expr, ..., result_expr)` inline local variable binding expression
///
/// Syntax: `WITH(x AS expr1, y AS expr2, body_expr)`
/// Each `name AS expr` pair is a binding; the final expression (without AS) is the result
pub fn parse_bigquery_with_expression(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<BigqueryDialect>(); // WITH
  context.expect::<BigqueryDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  loop {
    // Binding: `name AS expr` - look ahead for identifier followed by AS
    let is_binding = matches!(
      context.next_significant_kind::<BigqueryDialect>(),
      OreqlSyntaxKind::Identifier
    ) && matches!(
      context
        .peek_nth_significant_token::<BigqueryDialect>(1)
        .kind,
      OreqlSyntaxKind::KeywordAs
    );
    if is_binding {
      context.builder.start_node();
      BigqueryDialect::parse_identifier(context); // var name
      context.eat_next_significant_token::<BigqueryDialect>(); // AS
      BigqueryDialect::parse_expression(context); // binding value
      context
        .builder
        .finish_node(OreqlSyntaxKind::AliasExpression);
      context.eat_if::<BigqueryDialect>(OreqlSyntaxKind::Comma);
    } else {
      // Final result expression (no AS)
      BigqueryDialect::parse_expression(context);
      break;
    }
  }
  context.expect::<BigqueryDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse `RANGE<DATE|DATETIME|TIMESTAMP> 'value'` BigQuery range literal (prefix atom)
pub fn parse_bigquery_range_literal(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  debug_assert!(
    context.is_at_significant_kind::<BigqueryDialect>(OreqlSyntaxKind::KeywordRange)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<BigqueryDialect>(); // RANGE
  context.expect::<BigqueryDialect>(
    OreqlSyntaxKind::Lt,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "<" },
  );
  // Inner type: DATE, DATETIME, or TIMESTAMP
  BigqueryDialect::parse_data_type(context);
  context.expect::<BigqueryDialect>(
    OreqlSyntaxKind::Gt,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ">" },
  );
  // Optional range value string literal
  if context.is_at_significant_kind::<BigqueryDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<BigqueryDialect>();
    context
      .builder
      .finish_node(OreqlSyntaxKind::StringLiteral);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::RangeLiteral);
}
