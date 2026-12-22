use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::OracleDialect;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

/// [Dispatch handler] Parse Oracle `expr(+)` outer join postfix operator
#[inline]
pub fn parse_oracle_outer_join_plus(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  context.eat_next_significant_token::<OracleDialect>(); // (+)
  context
    .builder
    .finish_node(OreqlSyntaxKind::UnaryExpression);
}

/// [Dispatch handler] Parse Oracle `expr IS [NOT] A SET`, or delegate to base `IS` expression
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

/// [Dispatch handler] Parse Oracle `expr MULTISET {UNION | INTERSECT | EXCEPT} [ALL | DISTINCT] expr`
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

/// [Dispatch handler] Parse Oracle `MULTISET(subquery)` nested table constructor
#[inline]
pub fn parse_oracle_multiset_constructor(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // MULTISET
  context.builder.start_node(); // SubqueryExpression
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  OracleDialect::parse_dml_query_statement(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::SubqueryExpression);
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse Oracle prefix unary operator (`PRIOR`, `CONNECT_BY_ROOT`)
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

/// [Dispatch handler] Parse Oracle `KEEP (DENSE_RANK {FIRST|LAST} ORDER BY ...)` postfix operator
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

/// [Dispatch handler] Parse Oracle `MATCH_RECOGNIZE (...)` table expression postfix
#[inline]
pub fn parse_oracle_match_recognize(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // MATCH_RECOGNIZE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    let mut depth = 1usize;
    while depth > 0 && context.next_significant_kind::<OracleDialect>() != OreqlSyntaxKind::Eof {
      let next_kind = context.next_significant_kind::<OracleDialect>();
      if next_kind == OreqlSyntaxKind::LParen {
        depth += 1;
      } else if next_kind == OreqlSyntaxKind::RParen {
        depth -= 1;
      }
      context.eat_next_significant_token::<OracleDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MatchRecognizeExpression);
}

/// [Dispatch handler] Parse Oracle `VERSIONS PERIOD FOR p BETWEEN ts1 AND ts2` application-time temporal query
/// (wired via `table_expression_postfixes`)
#[inline]
pub fn parse_oracle_versions_period_for(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // VERSIONS
  context.eat_next_significant_token::<OracleDialect>(); // PERIOD
  context.eat_next_significant_token::<OracleDialect>(); // FOR
  OracleDialect::parse_identifier(context); // period_name
  context.eat_next_significant_token::<OracleDialect>(); // BETWEEN
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::VersionsBetweenExpression);
}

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

/// [Dispatch handler] Parse Oracle `TREAT(expr AS type)` object type narrowing
#[inline]
pub fn parse_oracle_treat_expression(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // TREAT
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  context.builder.start_node();
  OracleDialect::parse_expression(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordAs,
    OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
  );
  OracleDialect::parse_data_type(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CastArgumentSpecialForm);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse Oracle `CAST(expr AS type [DEFAULT val ON CONVERSION ERROR] [FORMAT fmt])`
#[inline]
pub fn parse_oracle_cast_expression(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CAST
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  context.builder.start_node();
  OracleDialect::parse_expression(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordAs,
    OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
  );
  OracleDialect::parse_data_type(context);
  // Oracle extension: DEFAULT return_value ON CONVERSION ERROR
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordDefault) {
    context.eat_next_significant_token::<OracleDialect>(); // DEFAULT
    OracleDialect::parse_expression(context); // return_value
    if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordOn) {
      context.eat_next_significant_token::<OracleDialect>(); // ON
      // CONVERSION ERROR are not registered keywords: consume as identifiers
      if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
        context.eat_next_significant_token::<OracleDialect>(); // CONVERSION
      }
      if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
        context.eat_next_significant_token::<OracleDialect>(); // ERROR
      }
    }
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordFormat) {
    context.builder.start_node();
    context.eat_next_significant_token::<OracleDialect>(); // FORMAT
    OracleDialect::parse_expression(context);
    context.builder.finish_node(OreqlSyntaxKind::FormatClause);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CastArgumentSpecialForm);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse Oracle `VALIDATE_CONVERSION(expr AS type [FORMAT fmt])` conversion validation
#[inline]
pub fn parse_oracle_validate_conversion(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // VALIDATE_CONVERSION
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  context.builder.start_node();
  OracleDialect::parse_expression(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordAs,
    OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
  );
  OracleDialect::parse_data_type(context);
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordFormat) {
    context.builder.start_node();
    context.eat_next_significant_token::<OracleDialect>(); // FORMAT
    OracleDialect::parse_expression(context);
    context.builder.finish_node(OreqlSyntaxKind::FormatClause);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CastArgumentSpecialForm);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse Oracle `TRANSLATE(expr USING charset)` or `TRANSLATE(str, from, to)` (3-arg form)
#[inline]
pub fn parse_oracle_translate_expression(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // TRANSLATE
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  OracleDialect::parse_expression(context);
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordUsing) {
    // TRANSLATE(expr USING charset) form
    context.eat_next_significant_token::<OracleDialect>(); // USING
    OracleDialect::parse_expression(context);
  } else {
    // TRANSLATE(str, from_chars, to_chars) standard 3-arg form
    while context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
      OracleDialect::parse_expression(context);
    }
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse Oracle `XMLELEMENT(NAME tag_name [, attr_list] [, content ...])` XML builder
/// The NAME keyword is a soft keyword: in Oracle's tokenizer it appears as Identifier
/// If two consecutive identifiers appear before the first comma, the first is the soft `NAME`
/// keyword and the second is the element name
#[inline]
pub fn parse_oracle_xmlelement(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // XMLELEMENT
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  // Check for `NAME element_name` soft-keyword form: two consecutive identifiers before comma
  // peek_nth_significant_token(0) = current token (NAME), peek_nth_significant_token(1) = next
  let first_kind = context.peek_nth_significant_token::<OracleDialect>(0).kind;
  let second_kind = context.peek_nth_significant_token::<OracleDialect>(1).kind;
  if first_kind == OreqlSyntaxKind::Identifier && second_kind == OreqlSyntaxKind::Identifier {
    // First identifier is the soft NAME keyword, eat it then eat element name
    context.eat_next_significant_token::<OracleDialect>(); // NAME (as Identifier)
  }
  // Element name (identifier)
  OracleDialect::parse_identifier(context);
  // Optional comma-separated content expressions
  while context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
    OracleDialect::parse_expression(context);
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse Oracle `XMLQUERY(xquery [PASSING var] [RETURNING CONTENT|SEQUENCE [BY VALUE]])` XML query
/// The PASSING and RETURNING clauses are Oracle-specific XML argument forms
#[inline]
pub fn parse_oracle_xmlquery(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  use OreqlSyntaxKind::*;
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // XMLQUERY
  context.expect::<OracleDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  // XQuery string expression
  OracleDialect::parse_expression(context);
  // Optional PASSING clause: PASSING var [BY VALUE|REF]
  if context.eat_if::<OracleDialect>(KeywordPassing) {
    OracleDialect::parse_expression(context);
    // Optional BY VALUE or BY REF
    if context.eat_if::<OracleDialect>(KeywordBy) {
      context.eat_next_significant_token::<OracleDialect>(); // VALUE or REF
    }
  }
  // Optional RETURNING clause: RETURNING CONTENT|SEQUENCE [BY VALUE]
  if context.eat_if::<OracleDialect>(KeywordReturning) {
    context.eat_next_significant_token::<OracleDialect>(); // CONTENT or SEQUENCE
    if context.eat_if::<OracleDialect>(KeywordBy) {
      context.eat_next_significant_token::<OracleDialect>(); // VALUE
    }
  }
  // Optional NULL ON EMPTY / EMPTY ON EMPTY
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    KeywordNull | Identifier
  ) {
    let next2 = context.peek_nth_significant_token::<OracleDialect>(1).kind;
    if next2 == KeywordOn {
      context.eat_next_significant_token::<OracleDialect>(); // NULL or EMPTY (identifier)
      context.eat_next_significant_token::<OracleDialect>(); // ON
      context.eat_next_significant_token::<OracleDialect>(); // EMPTY
    }
  }
  context.expect::<OracleDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(CallExpression);
}
