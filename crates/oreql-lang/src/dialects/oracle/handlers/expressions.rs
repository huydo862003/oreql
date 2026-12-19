use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::OracleDialect;

/// Parse Oracle `expr IS [NOT] A SET`, or delegate to base `IS` expression
#[inline]
pub fn parse_oracle_is_expression(context: &mut ParserContext<'_>, config: &ExpressionConfig) {
  let mut lookahead = 1usize;
  let first_idx = context.get_token_index_of_nth_significant::<OracleDialect>(lookahead);
  if context.peek_nth_token::<OracleDialect>(first_idx).kind == OreqlSyntaxKind::KeywordNot {
    lookahead += 1;
  }
  let a_idx = context.get_token_index_of_nth_significant::<OracleDialect>(lookahead);
  let a_kind = context.peek_nth_token::<OracleDialect>(a_idx).kind;
  let is_a_ident = a_kind == OreqlSyntaxKind::KeywordA;
  let set_idx = context.get_token_index_of_nth_significant::<OracleDialect>(lookahead + 1);
  let is_set_kw =
    context.peek_nth_token::<OracleDialect>(set_idx).kind == OreqlSyntaxKind::KeywordSet;
  if is_a_ident && is_set_kw {
    context.eat_next_significant_token::<OracleDialect>(); // IS
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNot);
    context.eat_next_significant_token::<OracleDialect>(); // A
    context.eat_next_significant_token::<OracleDialect>(); // SET
    context
      .builder
      .finish_node(OreqlSyntaxKind::IsASetExpression);
  } else {
    context.parse_is_expression::<OracleDialect>(config);
  }
}

/// Parse Oracle `expr MULTISET {UNION | INTERSECT | EXCEPT} [ALL | DISTINCT] expr`
#[inline]
pub fn parse_oracle_multiset_expression(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig,
) {
  context.eat_next_significant_token::<OracleDialect>(); // MULTISET
  context.eat_next_significant_token::<OracleDialect>(); // UNION | INTERSECT | EXCEPT
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::KeywordDistinct
  ) {
    context.eat_next_significant_token::<OracleDialect>();
  }
  context.parse_expression_binding_power::<OracleDialect>(config, 51);
  context
    .builder
    .finish_node(OreqlSyntaxKind::MultisetExpression);
}

/// Parse Oracle prefix unary operator (`PRIOR`, `CONNECT_BY_ROOT`)
#[inline]
pub fn parse_oracle_prefix_unary(context: &mut ParserContext<'_>, config: &ExpressionConfig) {
  context.builder.start_node();
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>();
  context.builder.finish_node(OreqlSyntaxKind::Operator);
  context.parse_expression_binding_power::<OracleDialect>(config, 90);
  context
    .builder
    .finish_node(OreqlSyntaxKind::UnaryExpression);
}

/// Parse Oracle `KEEP (DENSE_RANK {FIRST|LAST} ORDER BY ...)` postfix operator
#[inline]
pub fn parse_oracle_keep_expression(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // KEEP
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordDenseRank);
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordFirst | OreqlSyntaxKind::KeywordLast
  ) {
    context.eat_next_significant_token::<OracleDialect>();
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordOrderBy) {
    OracleDialect::parse_order_by_clause(context);
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::KeepExpression);
}

/// Parse Oracle `MATCH_RECOGNIZE (...)` table expression postfix
#[inline]
pub fn parse_oracle_match_recognize(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // MATCH_RECOGNIZE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    let mut depth = 1usize;
    while depth > 0 && context.next_significant_kind::<OracleDialect>() != OreqlSyntaxKind::Eof {
      let k = context.next_significant_kind::<OracleDialect>();
      if k == OreqlSyntaxKind::LParen {
        depth += 1;
      } else if k == OreqlSyntaxKind::RParen {
        depth -= 1;
      }
      context.eat_next_significant_token::<OracleDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MatchRecognizeExpression);
}

/// Parse Oracle `VERSIONS BETWEEN {SCN | TIMESTAMP} expr AND expr` table expression postfix
#[inline]
pub fn parse_oracle_versions_between(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // VERSIONS
  context.eat_next_significant_token::<OracleDialect>(); // BETWEEN
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordTimestamp | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>(); // SCN | TIMESTAMP
  }
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::VersionsBetweenExpression);
}
