use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};

use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse a bare `[...]` list literal or list comprehension (prefix atom)
pub fn parse_list_expression(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LBracket));

  // Peek ahead: empty list?
  let next_after_bracket = context.peek_nth_significant_token::<DuckdbDialect>(1).kind;

  context.builder.start_node();
  context.eat_next_significant_token::<DuckdbDialect>(); // [

  if next_after_bracket == OreqlSyntaxKind::RBracket {
    // Empty list []
    context.eat_next_significant_token::<DuckdbDialect>(); // ]
    context
      .builder
      .finish_node(OreqlSyntaxKind::ArrayExpression);
    return;
  }

  DuckdbDialect::parse_expression(context);

  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordFor) {
    // List comprehension: [expr FOR x IN list IF cond]
    parse_comprehension_tail(context);
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::RBracket,
      OreqlDiagnosticKind::ExpectedToken { expected: "]" },
    );
    context
      .builder
      .finish_node(OreqlSyntaxKind::ListComprehensionExpression);
  } else {
    // Array literal
    while context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
      DuckdbDialect::parse_expression(context);
    }
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::RBracket,
      OreqlDiagnosticKind::ExpectedToken { expected: "]" },
    );
    context
      .builder
      .finish_node(OreqlSyntaxKind::ArrayExpression);
  }
}

fn parse_comprehension_tail(context: &mut ParserContext<'_>) {
  while context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordFor) {
    context.eat_next_significant_token::<DuckdbDialect>(); // FOR
    DuckdbDialect::parse_identifier(context);
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::KeywordIn,
      OreqlDiagnosticKind::ExpectedToken { expected: "IN" },
    );
    DuckdbDialect::parse_expression(context);
    if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordIf) {
      context.eat_next_significant_token::<DuckdbDialect>(); // IF
      DuckdbDialect::parse_expression(context);
    }
  }
}

/// [Dispatch handler] Parse `{key: value, ...}` struct literal (prefix atom)
pub fn parse_struct_literal(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LBrace));
  context.builder.start_node();
  context.eat_next_significant_token::<DuckdbDialect>(); // {

  if !context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::RBrace) {
    parse_struct_field(context);
    while context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
      parse_struct_field(context);
    }
  }

  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::RBrace,
    OreqlDiagnosticKind::ExpectedToken { expected: "}" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::StructExpression);
}

fn parse_struct_field(context: &mut ParserContext<'_>) {
  DuckdbDialect::parse_expression(context);
  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::Colon,
    OreqlDiagnosticKind::ExpectedToken { expected: ":" },
  );
  DuckdbDialect::parse_expression(context);
}

/// [Dispatch handler] Parse DuckDB list slice postfix `arr[1:3]`, `arr[2:]`, `arr[:3]`, `arr[1]`
/// Called as a postfix handler AFTER `start_node_at(checkpoint)` was done by the engine
pub fn parse_subscript_or_slice(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LBracket));
  context.eat_next_significant_token::<DuckdbDialect>(); // [

  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Colon) {
    // Open-start slice: [:n]
    context.eat_next_significant_token::<DuckdbDialect>(); // :
    if !context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::RBracket) {
      DuckdbDialect::parse_expression(context);
    }
  } else {
    DuckdbDialect::parse_expression(context);
    if context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Colon) {
      // Slice: [n:m] or [n:]
      if !context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::RBracket) {
        DuckdbDialect::parse_expression(context);
      }
    }
  }

  context.expect::<DuckdbDialect>(
    OreqlSyntaxKind::RBracket,
    OreqlDiagnosticKind::ExpectedToken { expected: "]" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::SubscriptExpression);
}

/// [Dispatch handler] Parse a `$name` or `$1` parameter placeholder (prefix atom for OreqlSyntaxKind::Variable token)
pub fn parse_variable_placeholder(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Variable));
  context.builder.start_node();
  context.eat_next_significant_token::<DuckdbDialect>();
  context
    .builder
    .finish_node(OreqlSyntaxKind::PlaceholderExpression);
}

/// [Dispatch handler] Parse DuckDB `expr AT TIME ZONE 'zone'` infix expression
pub fn parse_at_time_zone(context: &mut ParserContext<'_>, config: &ExpressionConfig<'_>) {
  context.eat_next_significant_token::<DuckdbDialect>(); // AT
  context.eat_next_significant_token::<DuckdbDialect>(); // TIME
  context.eat_next_significant_token::<DuckdbDialect>(); // ZONE
  context.builder.start_node();
  context.parse_expression_binding_power::<DuckdbDialect>(config, 91);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeZoneSpecification);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AtTimeZoneExpression);
}

/// [Dispatch handler] Parse `MAP {'a': 1, 'b': 2}` map literal (prefix atom)
pub fn parse_duckdb_map_literal(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordMap));
  context.builder.start_node();
  context.eat_next_significant_token::<DuckdbDialect>(); // MAP
  parse_struct_literal(context, _config);
  context.builder.finish_node(OreqlSyntaxKind::MapExpression);
}

/// [Dispatch handler] Parse `(expr) DAY [TO SECOND]` SQL standard interval qualifier postfix
pub fn parse_duckdb_interval_qualifier(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig,
) {
  // LHS is already wrapped via start_node_at by the infix dispatch engine
  context.eat_next_significant_token::<DuckdbDialect>(); // unit keyword (DAY, HOUR, etc.)
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordTo) {
    context.eat_next_significant_token::<DuckdbDialect>(); // TO
    DuckdbDialect::parse_identifier(context); // end unit (SECOND, MINUTE, etc.)
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::IntervalQualifiedExpression);
}

/// [Dispatch handler] Parse `#1` column ordinal reference (prefix atom)
pub fn parse_duckdb_hash_ordinal(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Hash));
  context.builder.start_node();
  context.eat_next_significant_token::<DuckdbDialect>(); // #
  context.eat_next_significant_token::<DuckdbDialect>(); // number
  context
    .builder
    .finish_node(OreqlSyntaxKind::DuckdbHashOrdinalExpression);
}

/// [Dispatch handler] Parse DuckDB `*expr` column unpack prefix operator (e.g. `*COLUMNS(*)`)
///
/// When `*` immediately precedes a function call or identifier (without an intervening clause
/// keyword), it is a Python-style argument unpack operator. Bare `*` (followed by a clause
/// keyword, comma, or closing bracket) is treated as a plain StarExpression.
pub fn parse_duckdb_star_unpack(context: &mut ParserContext<'_>, _config: &ExpressionConfig) {
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Star));
  let next = context.peek_nth_significant_token::<DuckdbDialect>(1).kind;
  // Unpack only when followed by an identifier or `(` - never a clause keyword or boundary
  let is_unpack = matches!(
    next,
    OreqlSyntaxKind::Identifier | OreqlSyntaxKind::LParen | OreqlSyntaxKind::KeywordColumns
  );
  if is_unpack {
    context.builder.start_node();
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>(); // *
    context.builder.finish_node(OreqlSyntaxKind::Operator);
    DuckdbDialect::parse_expression(context);
    context
      .builder
      .finish_node(OreqlSyntaxKind::UnaryExpression);
  } else {
    // Bare `*` - fall through to default StarExpression handling
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>(); // *
    context.builder.finish_node(OreqlSyntaxKind::StarExpression);
  }
}
