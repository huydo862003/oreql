use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// Parse `CREATE [OR REPLACE] STREAM [IF NOT EXISTS] name { ON source | CLONE src } [properties]`
///
/// Source variants (after ON):
/// - `TABLE name`
/// - `DYNAMIC TABLE name`
/// - `VIEW name`
/// - `EVENT TABLE name`
/// - `EXTERNAL TABLE name`
/// - `STAGE name`
pub fn parse_snowflake_create_stream(context: &mut ParserContext<'_>) {
  context.builder.start_node();

  // CREATE
  context.eat_next_significant_token::<SnowflakeDialect>();

  // Optional OR REPLACE
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordOr) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // OR
    context.eat_next_significant_token::<SnowflakeDialect>(); // REPLACE
  }

  // STREAM keyword
  context.eat_next_significant_token::<SnowflakeDialect>();

  // Optional IF NOT EXISTS
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordIf) {
    context.builder.start_node();
    context.eat_next_significant_token::<SnowflakeDialect>(); // IF
    context.eat_next_significant_token::<SnowflakeDialect>(); // NOT
    context.eat_next_significant_token::<SnowflakeDialect>(); // EXISTS
    context.builder.finish_node(IfNotExistsClause);
  }

  // Stream name
  SnowflakeDialect::parse_name_reference(context);

  // Source clause
  if context.is_at_significant_kind::<SnowflakeDialect>(KeywordClone) {
    // CLONE src
    context.eat_next_significant_token::<SnowflakeDialect>(); // CLONE
    SnowflakeDialect::parse_name_reference(context);
  } else if context.is_at_significant_kind::<SnowflakeDialect>(KeywordOn) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // ON

    // Optional modifier: DYNAMIC, EVENT, EXTERNAL
    let next = context.next_significant_kind::<SnowflakeDialect>();
    if matches!(next, KeywordDynamic | KeywordEvent) {
      context.eat_next_significant_token::<SnowflakeDialect>(); // DYNAMIC / EVENT
    } else if next == Identifier {
      // EXTERNAL tokenizes as Identifier in Snowflake
      let peeked = context.peek_next_significant_token::<SnowflakeDialect>();
      if peeked.kind == KeywordTable {
        context.eat_next_significant_token::<SnowflakeDialect>(); // EXTERNAL
      }
    }

    // Object kind: TABLE, VIEW, STAGE, or bare identifier
    let obj = context.next_significant_kind::<SnowflakeDialect>();
    if matches!(
      obj,
      KeywordTable | KeywordView | KeywordStage
    ) {
      context.eat_next_significant_token::<SnowflakeDialect>();
    }

    // Object name
    if !matches!(
      context.next_significant_kind::<SnowflakeDialect>(),
      Eof | Semicolon | CustomStatementDelimiter
    ) {
      SnowflakeDialect::parse_name_reference(context);
    }
  }

  // Remaining key[=]value properties (APPEND_ONLY=TRUE, SHOW_INITIAL_ROWS=TRUE, etc.)
  loop {
    let next = context.next_significant_kind::<SnowflakeDialect>();
    if matches!(
      next,
      Eof | Semicolon | CustomStatementDelimiter
    ) {
      break;
    }
    // eat key = value
    context.eat_next_significant_token::<SnowflakeDialect>(); // key
    context.eat_if::<SnowflakeDialect>(Eq);
    if !matches!(
      context.next_significant_kind::<SnowflakeDialect>(),
      Eof | Semicolon | CustomStatementDelimiter
    ) {
      SnowflakeDialect::parse_expression(context); // value
    }
  }

  context.builder.finish_node(CreateStreamStatement);
}
