use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::ClickhouseDialect;

/// [Dispatch handler] Parse `OPTIMIZE TABLE t [PARTITION p] [FINAL] [DEDUPLICATE]`
pub fn parse_optimize_table_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordOptimize)
  );
  context.eat_next_significant_token::<ClickhouseDialect>(); // OPTIMIZE
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordTable);
  // Table name
  if !matches!(
    context.next_significant_kind::<ClickhouseDialect>(),
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    ClickhouseDialect::parse_name_reference(context);
  }
  // Optional ON CLUSTER
  if context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // ON
    context.eat_next_significant_token::<ClickhouseDialect>(); // CLUSTER
    ClickhouseDialect::parse_identifier(context);
  }
  // Optional PARTITION expr
  if context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordPartition) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // PARTITION
    ClickhouseDialect::parse_expression(context);
  }
  // Optional FINAL
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordFinal);
  // Optional DEDUPLICATE [BY expr]
  let next = context.next_significant_kind::<ClickhouseDialect>();
  if next == OreqlSyntaxKind::Identifier {
    // DEDUPLICATE is not a keyword in ClickHouse tokenizer
    context.eat_next_significant_token::<ClickhouseDialect>(); // DEDUPLICATE
    if context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordBy) {
      context.eat_next_significant_token::<ClickhouseDialect>(); // BY
      ClickhouseDialect::parse_expression(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OptimizeStatement);
}

/// [Dispatch handler] Parse `SYSTEM action [table]` ClickHouse SYSTEM command
pub fn parse_system_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordSystem)
  );
  context.eat_next_significant_token::<ClickhouseDialect>(); // SYSTEM
  // Consume all remaining tokens until end of statement
  loop {
    let next = context.next_significant_kind::<ClickhouseDialect>();
    if matches!(
      next,
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      break;
    }
    context.eat_next_significant_token::<ClickhouseDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::SystemStatement);
}

/// [Dispatch handler] Parse `KILL QUERY WHERE ...` or `KILL MUTATION WHERE ...`
pub fn parse_kill_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordKill));
  context.eat_next_significant_token::<ClickhouseDialect>(); // KILL
  // QUERY or MUTATION (identifier)
  let next = context.next_significant_kind::<ClickhouseDialect>();
  if !matches!(
    next,
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // QUERY or MUTATION
  }
  // Optional WHERE clause
  if context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordWhere) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // WHERE
    ClickhouseDialect::parse_expression(context);
  }
  // Optional SYNC/ASYNC
  let next = context.next_significant_kind::<ClickhouseDialect>();
  if next == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<ClickhouseDialect>(); // SYNC or ASYNC
  }
  context.builder.finish_node(OreqlSyntaxKind::KillStatement);
}

/// [Dispatch handler] Parse `EXCHANGE TABLES t1 AND t2`
pub fn parse_exchange_tables_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordExchange)
  );
  context.eat_next_significant_token::<ClickhouseDialect>(); // EXCHANGE
  // TABLES (identifier)
  if context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::Identifier) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // TABLES
  }
  // First table name
  ClickhouseDialect::parse_name_reference(context);
  // AND
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordAnd);
  // Second table name
  ClickhouseDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExchangeTablesStatement);
}

/// [Dispatch handler] Parse `CHECK TABLE t`
pub fn parse_check_table_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordCheck));
  context.eat_next_significant_token::<ClickhouseDialect>(); // CHECK
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordTable);
  ClickhouseDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckTableStatement);
}

/// [Dispatch handler] Parse `DETACH TABLE t`: detach a table without dropping it
pub fn parse_detach_table_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordDetach)
  );
  context.eat_next_significant_token::<ClickhouseDialect>(); // DETACH
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordTable);
  ClickhouseDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::DetachStatement);
}

/// [Dispatch handler] Parse `ATTACH TABLE t`: re-attach a previously detached table
pub fn parse_attach_table_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordAttach)
  );
  context.eat_next_significant_token::<ClickhouseDialect>(); // ATTACH
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordTable);
  ClickhouseDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AttachStatement);
}

/// [Dispatch handler] Parse `RENAME TABLE t1 TO t2 [, t3 TO t4 ...]`
pub fn parse_rename_table_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<ClickhouseDialect>(OreqlSyntaxKind::KeywordRename)
  );
  context.eat_next_significant_token::<ClickhouseDialect>(); // RENAME
  context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordTable);
  // Parse comma-separated pairs: old_name TO new_name
  loop {
    ClickhouseDialect::parse_name_reference(context);
    context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::KeywordTo);
    ClickhouseDialect::parse_name_reference(context);
    if !context.eat_if::<ClickhouseDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::RenameTableStatement);
}
