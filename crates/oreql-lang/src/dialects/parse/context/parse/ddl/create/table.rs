use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::DialectParserConfig;
use crate::dialects::parse::context::ParseStatementState;
use crate::dialects::parse::context::ParserContext;
use crate::types::StatementModifier;

impl<D: DialectParser> ParserContext<'_, D> {
  /// Check if a conflict group has been seen in `CreateTable` state and emit a diagnostic if so
  fn check_and_emit_conflict(&mut self, group: u8) {
    let conflicting = match &mut self.statement_state {
      ParseStatementState::CreateTable { seen_conflicts } => seen_conflicts.test_and_insert(group),
      _ => false,
    };
    if conflicting {
      let peek = D::peek_next_significant_token(self);
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(crate::OreqlDiagnosticKind::ConflictingModifiers, start, end);
    }
  }

  /// Parse `CREATE [prefix] TABLE [postfix] (...)`,
  /// e.g `CREATE GLOBAL TEMPORARY TABLE IF NOT EXISTS t (id INT)`
  #[inline]
  pub fn parse_create_table(&mut self) {
    self.begin_statement_state(
      ParseStatementState::CreateTable {
        seen_conflicts: oreql_utils::ByteSet::new(),
      },
    );
    self
      .builder
      .start_node(OreqlSyntaxKind::CreateTableStatement);
    let (create_kind, _) = D::eat_next_significant_token(self);
    debug_assert_eq!(
      create_kind,
      OreqlSyntaxKind::KeywordCreate,
      "parse_create_table called on non-CREATE token"
    );
    D::parse_create_table_prefix_action_modifier(self);
    D::parse_create_table_prefix_entity_modifier(self);
    let (table_kind, _) = D::eat_next_significant_token(self);
    debug_assert_eq!(
      table_kind,
      OreqlSyntaxKind::KeywordTable,
      "parse_create_table expected TABLE token"
    );
    D::parse_create_table_postfix_action_modifier(self);
    D::parse_create_table_postfix_entity_modifier(self);
    D::parse_table_reference(self);
    D::parse_create_table_body(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
    self.end_statement_state();
  }

  /// Parse action modifiers before `TABLE`,
  /// e.g `[OR REPLACE | OR ALTER]` in `CREATE OR REPLACE ... TABLE`
  #[inline]
  pub fn parse_create_table_prefix_action_modifier(&mut self, config: &DialectParserConfig) {
    parse_modifiers::<D>(
      self,
      config.create_table_prefix_action_modifiers,
      OreqlSyntaxKind::CreateTablePrefixActionModifier,
    );
  }

  /// Parse entity modifiers before `TABLE`,
  /// e.g `[GLOBAL] [TEMPORARY]` in `CREATE GLOBAL TEMPORARY TABLE`
  #[inline]
  pub fn parse_create_table_prefix_entity_modifier(&mut self, config: &DialectParserConfig) {
    parse_modifiers::<D>(
      self,
      config.create_table_prefix_entity_modifiers,
      OreqlSyntaxKind::CreateTablePrefixEntityModifier,
    );
  }

  /// Parse action modifiers after `TABLE`,
  /// e.g `[IF NOT EXISTS]` in `CREATE TABLE IF NOT EXISTS t`
  #[inline]
  pub fn parse_create_table_postfix_action_modifier(&mut self, config: &DialectParserConfig) {
    parse_modifiers::<D>(
      self,
      config.create_table_postfix_action_modifiers,
      OreqlSyntaxKind::CreateTablePostfixActionModifier,
    );
  }

  /// Parse entity modifiers after `TABLE`
  #[inline]
  pub fn parse_create_table_postfix_entity_modifier(&mut self, config: &DialectParserConfig) {
    parse_modifiers::<D>(
      self,
      config.create_table_postfix_entity_modifiers,
      OreqlSyntaxKind::CreateTablePostfixEntityModifier,
    );
  }

  /// Parse the table body (column definitions, constraints, or `AS SELECT ...`),
  /// e.g `(id INT PRIMARY KEY, name VARCHAR(255))`
  #[inline]
  pub fn parse_create_table_body(&mut self) {
    let kind = D::peek_next_significant_token(self).kind;
    if kind == OreqlSyntaxKind::LParen {
      D::eat_next_significant_token(self);
      let mut depth = 1usize;
      while depth > 0 {
        let next = D::peek_next_significant_token(self).kind;
        if next == OreqlSyntaxKind::Eof {
          break;
        }
        match next {
          OreqlSyntaxKind::LParen => depth += 1,
          OreqlSyntaxKind::RParen => depth -= 1,
          _ => {}
        }
        D::eat_next_significant_token(self);
      }
    } else if kind == OreqlSyntaxKind::KeywordAs {
      D::eat_next_significant_token(self);
      D::parse_dml_query_statement(self);
    }
  }
}

/// Parse modifiers from a config, wrapping matched ones in `node_kind`
fn parse_modifiers<D: DialectParser>(
  context: &mut ParserContext<'_, D>,
  config: &[StatementModifier],
  node_kind: OreqlSyntaxKind,
) {
  let mut last_rank = 0u8;
  let mut has_started = false; // Whether we have started parsing modifiers

  loop {
    let matched = config.iter().find(|modifier| {
      modifier.rank > last_rank && D::peek_significant_sequence(context, modifier.sequence)
    });
    let Some(modifier) = matched else { break };
    if let Some(group) = modifier.conflict_group {
      context.check_and_emit_conflict(group);
    }
    if !has_started {
      context.builder.start_node(node_kind);
      has_started = true;
    }
    last_rank = modifier.rank;
    D::eat_significant_sequence(context, modifier.sequence, None);
  }

  if has_started {
    context.builder.finish_node(node_kind);
  }
}

#[cfg(test)]
mod tests {
  use crate::dialects::parse::DialectParser;
  use crate::dialects::parse::context::ParserContext;
  use crate::{OreqlStringPool, OreqlSyntaxKind};

  struct TestDialect;
  impl DialectParser for TestDialect {}

  fn parse_create_table_sql(sql: &str) -> crate::SyntaxTree {
    let pool = OreqlStringPool::new(sql);
    let mut ctx = ParserContext::<TestDialect>::new(&pool);
    TestDialect::parse_statement(&mut ctx);
    ctx.builder.finish()
  }

  #[test]
  fn simple_create_table() {
    let tree = parse_create_table_sql("CREATE TABLE t (id INT)");
    let node = tree.root;
    assert_eq!(node.kind(&tree), OreqlSyntaxKind::CreateTableStatement);
    let table_ref = node
      .children(&tree)
      .find(|child| child.kind(&tree) == OreqlSyntaxKind::TableReference);
    assert!(table_ref.is_some());
  }

  #[test]
  fn create_global_temp_if_not_exists() {
    let tree = parse_create_table_sql(
      "CREATE GLOBAL TEMPORARY TABLE IF NOT EXISTS db.t (id INT, name VARCHAR(255))",
    );
    let node = tree.root;
    assert_eq!(node.kind(&tree), OreqlSyntaxKind::CreateTableStatement);
    assert!(
      node
        .children(&tree)
        .any(|child| child.kind(&tree) == OreqlSyntaxKind::CreateTablePrefixEntityModifier)
    );
    assert!(
      node
        .children(&tree)
        .any(|child| child.kind(&tree) == OreqlSyntaxKind::CreateTablePostfixActionModifier)
    );
    let table_ref = node
      .children(&tree)
      .find(|child| child.kind(&tree) == OreqlSyntaxKind::TableReference);
    assert!(table_ref.is_some());
  }
}
