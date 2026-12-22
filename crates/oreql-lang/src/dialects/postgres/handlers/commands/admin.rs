use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse `CHECKPOINT` (Postgres WAL checkpoint)
pub fn parse_postgres_checkpoint_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordCheckpoint)
  );
  context.eat_next_significant_token::<PostgresDialect>(); // CHECKPOINT
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckpointStatement);
}

/// [Dispatch handler] Parse `CLUSTER [table [USING index]]`
pub fn parse_cluster_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordCluster));
  context.eat_next_significant_token::<PostgresDialect>(); // CLUSTER
  // Optional table name
  if !context.is_at_statement_end::<PostgresDialect>()
    && !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordUsing)
  {
    PostgresDialect::parse_name_reference(context);
  }
  // Optional USING index
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordUsing) {
    PostgresDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusterStatement);
}

/// [Dispatch handler] Parse `UNLISTEN { channel | * }`
pub fn parse_unlisten_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordUnlisten)
  );
  context.eat_next_significant_token::<PostgresDialect>(); // UNLISTEN
  // channel name or *
  if !context.is_at_statement_end::<PostgresDialect>() {
    context.eat_next_significant_token::<PostgresDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::UnlistenStatement);
}

/// [Dispatch handler] Parse `DISCARD { ALL | PLANS | SEQUENCES | TEMPORARY | TEMP }`
pub fn parse_discard_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordDiscard));
  context.eat_next_significant_token::<PostgresDialect>(); // DISCARD
  // target modifier: ALL, PLANS, SEQUENCES, TEMPORARY, TEMP
  if !context.is_at_statement_end::<PostgresDialect>() {
    context.eat_next_significant_token::<PostgresDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DiscardStatement);
}

/// [Dispatch handler] Parse `SECURITY LABEL [FOR provider] ON object IS label`
pub fn parse_security_label_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordSecurity)
  );
  context.eat_next_significant_token::<PostgresDialect>(); // SECURITY
  context.eat_next_significant_token::<PostgresDialect>(); // LABEL
  // Optional FOR provider
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordFor) {
    PostgresDialect::parse_identifier(context);
  }
  // ON object_type object_name
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordOn);
  // object type keyword (TABLE, COLUMN, etc.)
  if !context.is_at_statement_end::<PostgresDialect>() {
    context.eat_next_significant_token::<PostgresDialect>(); // TABLE / COLUMN /
  }
  // object name
  if !context.is_at_statement_end::<PostgresDialect>()
    && !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordIs)
  {
    PostgresDialect::parse_name_reference(context);
  }
  // IS label
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordIs)
    && !context.is_at_statement_end::<PostgresDialect>() {
      PostgresDialect::parse_expression(context);
    }
  context
    .builder
    .finish_node(OreqlSyntaxKind::SecurityLabelStatement);
}
