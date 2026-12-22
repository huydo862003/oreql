use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// Parse `CREATE [OR REPLACE] ALERT [IF NOT EXISTS] name ON SCHEDULE n MINUTE IF (condition) THEN action`
pub fn parse_snowflake_create_alert(context: &mut ParserContext<'_>) {
  context.builder.start_node();

  // CREATE
  context.eat_next_significant_token::<SnowflakeDialect>();

  // Optional OR REPLACE
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordOr) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // OR
    context.eat_next_significant_token::<SnowflakeDialect>(); // REPLACE
  }

  // ALERT
  context.eat_next_significant_token::<SnowflakeDialect>();

  // Optional IF NOT EXISTS
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.builder.start_node();
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    context.eat_next_significant_token::<SnowflakeDialect>(); // NOT
    context.eat_next_significant_token::<SnowflakeDialect>(); // EXISTS
    context.builder.finish_node(IfNotExistsClause);
  }

  // Alert name
  SnowflakeDialect::parse_name_reference(context);

  // ON SCHEDULE n MINUTE|HOUR|DAY|
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordOn) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // ON
    context.eat_if::<SnowflakeDialect>(KeywordSchedule);
    // Interval value and unit (e.g. 1 MINUTE)
    while !matches!(
      context.next_significant_kind::<SnowflakeDialect>(),
      KeywordIf | Eof | Semicolon | CustomStatementDelimiter
    ) {
      context.eat_next_significant_token::<SnowflakeDialect>();
    }
  }

  // IF (condition)
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    if context.eat_if::<SnowflakeDialect>(LParen) {
      context.builder.start_node();
      let mut depth = 1usize;
      while depth > 0
        && !matches!(
          context.next_significant_kind::<SnowflakeDialect>(),
          Eof | Semicolon | CustomStatementDelimiter
        )
      {
        let kind = context.next_significant_kind::<SnowflakeDialect>();
        if kind == LParen {
          depth += 1;
        } else if kind == RParen {
          depth -= 1;
          if depth == 0 {
            break;
          }
        }
        context.eat_next_significant_token::<SnowflakeDialect>();
      }
      context.builder.finish_node(ExistsExpression);
      context.eat_if::<SnowflakeDialect>(RParen);
    }
  }

  // THEN action
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordThen) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // THEN
    SnowflakeDialect::parse_statement(context);
  }

  context.builder.finish_node(CreateAlertStatement);
}
