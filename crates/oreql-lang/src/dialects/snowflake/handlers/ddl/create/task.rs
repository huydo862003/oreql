use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// Parse `CREATE [OR REPLACE] TASK [IF NOT EXISTS] name [properties...] AS sql_statement`
///
/// Properties (key = value or standalone):
/// - `WAREHOUSE = wh_name`
/// - `SCHEDULE = 'n MINUTES' | 'USING CRON expr TZ'`
/// - `USER_TASK_MANAGED_INITIAL_WAREHOUSE_SIZE = 'XSMALL'`
/// - `SUSPEND_TASK_AFTER_NUM_FAILURES = n`
/// - `USER_TASK_TIMEOUT_MS = n`
/// - `ERROR_INTEGRATION = name`
/// - `ALLOW_OVERLAPPING_EXECUTION = TRUE`
/// - `TASK_AUTO_RETRY_ATTEMPTS = n`
/// - `TARGET_COMPLETION_INTERVAL = 'n HOURS'`
/// - `OVERLAP_POLICY = { NO_OVERLAP | ALLOW_CHILD_OVERLAP | ALLOW_ALL_OVERLAP }`
/// - `FINALIZE = 'task_name'`
/// - `SUCCESS_INTEGRATION = name`
/// - `CONFIG = 'json_string'`
/// - `LOG_LEVEL = 'INFO'`
/// - `USER_TASK_MINIMUM_TRIGGER_INTERVAL_IN_SECONDS = n`
/// - `AFTER parent_task_name [, parent_task_name ...]`
/// - `WHEN condition`
/// - `CLONE src`
pub fn parse_snowflake_create_task(context: &mut ParserContext<'_>) {
  context.builder.start_node();

  // CREATE
  context.eat_next_significant_token::<SnowflakeDialect>();

  // Optional OR REPLACE / OR ALTER
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordOr) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // OR
    context.eat_next_significant_token::<SnowflakeDialect>(); // REPLACE / ALTER
  }

  // TASK keyword
  context.eat_next_significant_token::<SnowflakeDialect>();

  // Optional IF NOT EXISTS
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.builder.start_node();
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    context.eat_next_significant_token::<SnowflakeDialect>(); // NOT
    context.eat_next_significant_token::<SnowflakeDialect>(); // EXISTS
    context.builder.finish_node(IfNotExistsClause);
  }

  // Task name
  SnowflakeDialect::parse_name_reference(context);

  // CLONE src: alternative form
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordClone) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // CLONE
    SnowflakeDialect::parse_name_reference(context);
    context.builder.finish_node(CreateTaskStatement);
    return;
  }

  // Properties loop: consume key[=value] pairs until WHEN, AS, or end of input
  loop {
    let next = context.next_significant_kind::<SnowflakeDialect>();
    match next {
      Eof | Semicolon | CustomStatementDelimiter | KeywordAs => break,
      KeywordWhen => {
        // WHEN condition: consume WHEN and then the condition expression
        context.eat_next_significant_token::<SnowflakeDialect>(); // WHEN
        SnowflakeDialect::parse_expression(context); // condition
      }
      // EXECUTE AS USER name
      KeywordExecute => {
        let peeked = context.peek_nth_significant_token::<SnowflakeDialect>(1);
        if peeked.kind == KeywordAs {
          context.eat_next_significant_token::<SnowflakeDialect>(); // EXECUTE
          context.eat_next_significant_token::<SnowflakeDialect>(); // AS
          // USER / OWNER / CALLER is usually an Identifier or keyword
          if !matches!(
            context.next_significant_kind::<SnowflakeDialect>(),
            Eof | Semicolon | CustomStatementDelimiter | KeywordAs
          ) {
            context.eat_next_significant_token::<SnowflakeDialect>(); // USER/OWNER/CALLER
            // Optional name after USER
            if !matches!(
              context.next_significant_kind::<SnowflakeDialect>(),
              Eof | Semicolon | CustomStatementDelimiter | KeywordAs
            ) {
              let next2 = context.next_significant_kind::<SnowflakeDialect>();
              if next2 == Identifier {
                context.eat_next_significant_token::<SnowflakeDialect>(); // name
              }
            }
          }
        } else {
          context.eat_next_significant_token::<SnowflakeDialect>(); // EXECUTE (key without AS)
          if context.eat_if::<SnowflakeDialect>(Eq) {
            SnowflakeDialect::parse_expression(context); // value
          }
        }
      }
      Identifier => {
        context.eat_next_significant_token::<SnowflakeDialect>(); // key
        if context.eat_if::<SnowflakeDialect>(Eq) {
          SnowflakeDialect::parse_expression(context); // value
        }
      }
      _ => {
        // key [= value] pair (WAREHOUSE, SCHEDULE, identifiers like USER_TASK_TIMEOUT_MS, etc.)
        context.eat_next_significant_token::<SnowflakeDialect>(); // key
        if context.eat_if::<SnowflakeDialect>(Eq) {
          SnowflakeDialect::parse_expression(context); // value
        }
      }
    }
  }

  // AS sql_statement
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordAs) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // AS
    // Parse the body SQL as a sub-statement
    SnowflakeDialect::parse_statement(context);
  }

  context.builder.finish_node(CreateTaskStatement);
}
