use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;
use crate::dialects::mysql::handlers::ddl::create::view::parse_create_view_definer_modifier;

/// [Dispatch handler] Parse MySQL `CREATE [DEFINER = ...] EVENT [IF NOT EXISTS] name ON SCHEDULE ... DO stmt`
pub fn parse_create_event(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordCreate));
  context.eat_next_significant_token::<MysqlDialect>(); // CREATE
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDefiner) {
    parse_create_view_definer_modifier(context);
  }
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::KeywordEvent,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "EVENT" },
  );
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_not_exists_clause::<MysqlDialect>();
  }
  MysqlDialect::parse_name_reference(context);
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::KeywordOn,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordSchedule) {
    context.eat_next_significant_token::<MysqlDialect>(); // SCHEDULE
    if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordEvery) {
      MysqlDialect::parse_expression(context);
      if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDay)
        || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordYear)
        || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordTime)
        || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::Identifier)
      {
        context.eat_next_significant_token::<MysqlDialect>();
      }
    } else if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordAt) {
      MysqlDialect::parse_expression(context);
    }
  }
  // Optional STARTS / ENDS / ON COMPLETION / ENABLE / DISABLE / COMMENT before DO
  while !matches!(
    context.next_significant_kind::<MysqlDialect>(),
    OreqlSyntaxKind::KeywordDo
      | OreqlSyntaxKind::Semicolon
      | OreqlSyntaxKind::CustomStatementDelimiter
      | OreqlSyntaxKind::Eof
  ) {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordDo) {
    MysqlDialect::parse_statement(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateEventStatement);
}
