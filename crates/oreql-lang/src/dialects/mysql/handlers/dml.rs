use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// Check whether a token kind terminates a MySQL LOAD source expression
fn is_load_source_boundary(kind: OreqlSyntaxKind) -> bool {
  matches!(
    kind,
    OreqlSyntaxKind::Eof
      | OreqlSyntaxKind::Semicolon
      | OreqlSyntaxKind::CustomStatementDelimiter
      | OreqlSyntaxKind::KeywordInto
      | OreqlSyntaxKind::KeywordReplace
      | OreqlSyntaxKind::KeywordIgnore
  )
}

/// Parse MySQL `LOAD {DATA | XML} [LOW_PRIORITY | CONCURRENT] [LOCAL] INFILE 'file' [REPLACE | IGNORE] INTO TABLE tbl_name ...`
pub fn parse_load_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordLoad));
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // LOAD

  // Optional DATA or XML
  if matches!(
    context.next_significant_kind::<MysqlDialect>(),
    OreqlSyntaxKind::KeywordData | OreqlSyntaxKind::KeywordXml
  ) {
    context.eat_next_significant_token::<MysqlDialect>();
  }

  // Optional LOW_PRIORITY, CONCURRENT, LOCAL modifiers
  loop {
    if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordLocal) {
      continue;
    }
    if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordLowPriority)
      || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordConcurrent)
    {
      context.eat_next_significant_token::<MysqlDialect>();
      continue;
    }
    break;
  }

  // Optional INFILE keyword followed by source file expression
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordInfile) {
    context.eat_next_significant_token::<MysqlDialect>();
    if !is_load_source_boundary(context.next_significant_kind::<MysqlDialect>()) {
      MysqlDialect::parse_expression(context);
    }
  } else if !is_load_source_boundary(context.next_significant_kind::<MysqlDialect>()) {
    MysqlDialect::parse_expression(context);
  }

  // Optional REPLACE or IGNORE
  if matches!(
    context.next_significant_kind::<MysqlDialect>(),
    OreqlSyntaxKind::KeywordReplace | OreqlSyntaxKind::KeywordIgnore
  ) {
    context.eat_next_significant_token::<MysqlDialect>();
  }

  // Optional INTO [TABLE] target
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordInto) {
    context.builder.start_node();
    context.eat_next_significant_token::<MysqlDialect>(); // INTO
    context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordTable);
    MysqlDialect::parse_table_reference(context);
    context.builder.finish_node(OreqlSyntaxKind::IntoClause);
  }

  // Optional PARTITION (...)
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordPartition)
    && context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen)
  {
    context.parse_parenthesized_expression_list::<MysqlDialect>();
  }

  // Optional CHARACTER SET / CHARSET charset_name
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordCharacterSet)
    || context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordCharset)
  {
    MysqlDialect::parse_identifier(context);
  }

  // Optional FIELDS | COLUMNS | LINES formatting clauses
  while context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordFields)
    || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordColumns)
    || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordLines)
  {
    context.eat_next_significant_token::<MysqlDialect>();
    loop {
      if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordOptionally) {
        context.eat_next_significant_token::<MysqlDialect>();
      } else if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordTerminated)
        || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordEnclosed)
        || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordEscaped)
        || context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordStarting)
      {
        context.eat_next_significant_token::<MysqlDialect>();
        context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordBy);
        MysqlDialect::parse_expression(context);
      } else {
        break;
      }
    }
  }

  // Optional IGNORE number {LINES | ROWS}
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordIgnore) {
    MysqlDialect::parse_expression(context);
    if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordLines) {
      context.eat_next_significant_token::<MysqlDialect>();
    } else {
      context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordRows);
    }
  }

  // Optional (col_name_or_user_var, ...)
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<MysqlDialect>();
  }

  // Optional SET assignments
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordSet) {
    context.parse_comma_separated_expressions::<MysqlDialect>();
  }

  context.builder.finish_node(OreqlSyntaxKind::LoadStatement);
}

/// Parse MySQL `WITH CONSISTENT SNAPSHOT` option in `START TRANSACTION`
pub fn parse_begin_with_consistent_snapshot(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordWith));
  context.eat_next_significant_token::<MysqlDialect>(); // WITH
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordConsistent) {
    context.eat_next_significant_token::<MysqlDialect>();
    if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordSnapshot) {
      context.eat_next_significant_token::<MysqlDialect>();
    }
  }
}
