use oreql_utils::{ByteSet, TrieMap};

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::dialects::parse::parser_config::CreateTableStatementConflictGroup;
use crate::dialects::parse::parser_config::CtasSupport;
use crate::types::{OreqlSyntaxNodeId, SyntaxDispatchTable, TextRange};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// Parse `CREATE [1] TABLE [2] name [3] { schema | CTAS | LIKE | CLONE } [4]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE GLOBAL TEMPORARY`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties (shared before dispatch)
  /// - [4] post-body properties (shared after dispatch)
  #[inline]
  pub fn parse_create_table<D: DialectParser>(&mut self, config: &CreateTableConfig) {
    self
      .builder
      .start_node(OreqlSyntaxKind::CreateTableStatement);

    // CREATE
    let (create_kind, _) = D::eat_next_significant_token(self);
    debug_assert_eq!(
      create_kind,
      OreqlSyntaxKind::KeywordCreate,
      "parse_create_table called on non-CREATE token"
    );

    // [1] prefix modifiers
    D::parse_create_table_prefix_modifier(self);

    // TABLE
    let (table_kind, _) = D::eat_next_significant_token(self);
    debug_assert_eq!(
      table_kind,
      OreqlSyntaxKind::KeywordTable,
      "parse_create_table expected TABLE token"
    );

    // [2] postfix modifiers
    D::parse_create_table_postfix_modifier(self);

    // name
    D::parse_table_reference(self);

    // [3] post-name
    D::parse_create_table_post_name(self);

    // dispatch
    let kind = D::peek_next_significant_token(self).kind;
    match kind {
      OreqlSyntaxKind::LParen => D::parse_create_table_schema(self),
      OreqlSyntaxKind::KeywordAs if config.ctas_support != CtasSupport::Unsupported => {
        D::parse_create_table_as(self);
      }
      _ => self.parse_create_table_copy_clause::<D>(config.copy_clauses),
    }

    // [4] post-body
    D::parse_create_table_post_body(self);

    let node = self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
    D::parse_create_table_check_conflict_groups(self, node);
  }

  /// Check for conflicting modifier/property groups in a `CREATE TABLE` statement
  pub fn parse_create_table_check_conflict_groups(
    &mut self,
    config: &CreateTableConflictGroupsConfig,
    node_id: OreqlSyntaxNodeId,
  ) {
    let mut seen_conflicts = ByteSet::new();
    let mut trie_node = 0usize;
    let mut match_start = 0u32;
    let mut conflict_range: Option<TextRange> = None;

    let node = self.builder.get_node(node_id);
    for child in node.children(node.tree) {
      let kind = child.kind(child.tree);
      if kind.is_trivia_group() {
        continue;
      }
      let range = child.text_range(child.tree);

      let next_node = match config.conflict_groups.step(trie_node, kind) {
        Some(next_node) => {
          if trie_node == 0 {
            match_start = range.start_byte_offset;
          }
          next_node
        }
        None => {
          trie_node = 0;
          match config.conflict_groups.step(0, kind) {
            Some(next_node) => {
              match_start = range.start_byte_offset;
              next_node
            }
            None => continue,
          }
        }
      };

      trie_node = next_node;
      if let Some(group) = config.conflict_groups.value_at(trie_node) {
        if seen_conflicts.test_and_insert(u8::from(group)) {
          conflict_range = Some(TextRange {
            start_byte_offset: match_start,
            end_byte_offset: range.end_byte_offset,
          });
          break;
        }
        trie_node = 0;
      }
    }

    if let Some(range) = conflict_range {
      self.emit_error(
        OreqlDiagnosticKind::ConflictingModifiers,
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
  }

  /// Schema path: `(columns) [post_schema]`
  #[inline]
  pub fn parse_create_table_schema<D: DialectParser>(&mut self, config: &CreateTableSchemaConfig) {
    D::eat_next_significant_token(self); // consume LParen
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
    D::parse_create_table_post_schema(self);
    if config.ctas_support == CtasSupport::QueryAndSchema
      && D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordAs
    {
      D::parse_create_table_as(self);
    }
  }

  /// CTAS path: `AS [post_alias] { SELECT ... | table_name }`
  #[inline]
  pub fn parse_create_table_as<D: DialectParser>(&mut self) {
    D::eat_next_significant_token(self); // consume AS
    D::parse_create_table_post_alias(self);
    match D::peek_next_significant_token(self).kind {
      OreqlSyntaxKind::KeywordSelect
      | OreqlSyntaxKind::KeywordWith
      | OreqlSyntaxKind::KeywordValues
      | OreqlSyntaxKind::LParen => D::parse_dml_query_statement(self),
      _ => D::parse_table_reference(self),
    }
  }

  /// Copy clause path: `LIKE other_table` | `[SHALLOW] CLONE other_table`
  #[inline]
  fn parse_create_table_copy_clause<D: DialectParser>(
    &mut self,
    copy_clauses: &SyntaxDispatchTable<CreateTableStatementConflictGroup>,
  ) {
    let Some((_, keyword_count)) = copy_clauses.match_prefix::<D>(self) else {
      return;
    };
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    for _ in 0..keyword_count {
      D::eat_next_significant_token(self);
    }
    D::parse_table_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::TableCopyClause);
  }

  /* Config-driven positions */

  #[inline]
  pub fn parse_create_table_prefix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePrefixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.modifiers);
  }

  #[inline]
  pub fn parse_create_table_postfix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePostfixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.modifiers);
  }

  // Property positions push tokens directly into the parent CreateTableStatement
  #[inline]
  pub fn parse_create_table_post_name<D: DialectParser>(
    &mut self,
    config: &CreateTablePostNameConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  #[inline]
  pub fn parse_create_table_post_schema<D: DialectParser>(
    &mut self,
    config: &CreateTablePostSchemaConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  #[inline]
  pub fn parse_create_table_post_alias<D: DialectParser>(
    &mut self,
    config: &CreateTablePostAliasConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  #[inline]
  pub fn parse_create_table_post_body<D: DialectParser>(
    &mut self,
    config: &CreateTablePostBodyConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }
}

/* Per-method config wrappers */
pub struct CreateTableConfig<'a> {
  pub ctas_support: CtasSupport,
  pub copy_clauses: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

pub struct CreateTableConflictGroupsConfig<'a> {
  pub conflict_groups: &'a TrieMap<OreqlSyntaxKind, CreateTableStatementConflictGroup>,
}

pub struct CreateTableSchemaConfig {
  pub ctas_support: CtasSupport,
}

pub struct CreateTablePrefixModifierConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

pub struct CreateTablePostfixModifierConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

pub struct CreateTablePostNameConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

pub struct CreateTablePostSchemaConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

pub struct CreateTablePostAliasConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

pub struct CreateTablePostBodyConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
}

#[cfg(test)]
mod tests {
  use crate::assert_tree;
  use crate::dialects::parse::DialectParser;
  use crate::dialects::parse::context::ParserContext;
  use crate::types::OreqlStringPool;

  struct TestDialect;
  impl DialectParser for TestDialect {}

  #[test]
  fn simple_create_table() {
    assert_tree!(
      "CREATE TABLE t (id INT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Whitespace " ")
  (KeywordInt "INT")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_with_modifiers() {
    assert_tree!(
      "CREATE OR REPLACE TEMPORARY TABLE IF NOT EXISTS t (id INT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Whitespace " ")
  (KeywordInt "INT")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_like() {
    assert_tree!(
      "CREATE TABLE t LIKE other",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
    );
  }

  #[test]
  fn create_table_conflicting_modifiers() {
    // GLOBAL and LOCAL both belong to VISIBILITY_SCOPE
    let pool = OreqlStringPool::new("CREATE GLOBAL LOCAL TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }

  #[test]
  fn create_table_non_conflicting_modifiers() {
    // OR REPLACE (REPLACEMENT_ACTION), GLOBAL (VISIBILITY_SCOPE), TEMPORARY (STORAGE_PERSISTENCE) are distinct groups
    let pool = OreqlStringPool::new("CREATE OR REPLACE GLOBAL TEMPORARY TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.is_empty());
  }

  #[test]
  fn create_table_or_replace_if_not_exists_conflict() {
    // OR REPLACE (prefix) and IF NOT EXISTS (postfix) both belong to REPLACEMENT_ACTION
    let pool = OreqlStringPool::new("CREATE OR REPLACE TABLE IF NOT EXISTS t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }
}
