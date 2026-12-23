use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `NEXT VALUE FOR seq_name [OVER (ORDER BY ...)]`
#[inline]
pub fn parse_tsql_next_value_for(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // NEXT
  context.eat_next_significant_token::<TsqlDialect>(); // VALUE
  context.eat_next_significant_token::<TsqlDialect>(); // FOR
  TsqlDialect::parse_name_reference(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOver) {
    TsqlDialect::parse_window_specification(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::NextValueForExpression);
}

/// [Dispatch handler] Parse T-SQL `PARSE(expr AS data_type [USING culture])` or `TRY_PARSE(...)`
#[inline]
pub fn parse_tsql_parse_fn(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // PARSE | TRY_PARSE
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  TsqlDialect::parse_expression(context);
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordAs,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
  );
  TsqlDialect::parse_data_type(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordUsing) {
    TsqlDialect::parse_expression(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::CallExpression);
}

/// [Dispatch handler] Parse T-SQL `expr AT TIME ZONE zone_expr`
#[inline]
pub fn parse_tsql_at_time_zone(context: &mut ParserContext<'_>, config: &ExpressionConfig<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // AT
  context.eat_next_significant_token::<TsqlDialect>(); // TIME
  context.eat_next_significant_token::<TsqlDialect>(); // ZONE
  context.builder.start_node();
  context.parse_expression_binding_power::<TsqlDialect>(config, 91);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeZoneSpecification);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AtTimeZoneExpression);
}

/// [Dispatch handler] Parse T-SQL `MATCH(graph_pattern)` expression
#[inline]
pub fn parse_tsql_match_expression(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // MATCH
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  let parse_graph_atom = |ctx: &mut ParserContext<'_>| {
    let mut depth = 0usize;
    loop {
      match ctx.next_significant_kind::<TsqlDialect>() {
        OreqlSyntaxKind::LParen => {
          depth += 1;
          ctx.eat_next_significant_token::<TsqlDialect>();
        }
        OreqlSyntaxKind::RParen if depth > 0 => {
          depth -= 1;
          ctx.eat_next_significant_token::<TsqlDialect>();
        }
        OreqlSyntaxKind::Identifier => {
          TsqlDialect::parse_identifier(ctx);
        }
        OreqlSyntaxKind::Minus
        | OreqlSyntaxKind::Arrow
        | OreqlSyntaxKind::Lt
        | OreqlSyntaxKind::Gt => {
          ctx.eat_next_significant_token::<TsqlDialect>();
        }
        _ => break,
      }
      if depth == 0
        && matches!(
          ctx.next_significant_kind::<TsqlDialect>(),
          OreqlSyntaxKind::RParen | OreqlSyntaxKind::KeywordAnd | OreqlSyntaxKind::Eof
        )
      {
        break;
      }
    }
  };
  parse_graph_atom(context);
  while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAnd) {
    parse_graph_atom(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::MatchExpression);
}
