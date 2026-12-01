use oreql_utils::TrieMap;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::dialects::parse::parser_config::{CreateTableStatementConflictGroup, CtasSupport};
use crate::types::{OreqlSyntaxNodeId, SyntaxDispatchTable};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// Parse `CREATE [1] TABLE [2] name [3] { schema | [AS] query | LIKE | CLONE } [4]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE MULTISET GLOBAL TEMPORARY`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties (shared before dispatch)
  /// - [4] post-body properties (shared after dispatch)
  #[inline]
  pub fn parse_create_table<D: DialectParser>(&mut self, config: &CreateTableConfig) {
    self
      .builder
      .start_node(OreqlSyntaxKind::CreateTableStatement);

    // CREATE (or dialect REPLACE)
    let (create_kind, _) = D::eat_next_significant_token(self);
    debug_assert!(
      matches!(
        create_kind,
        OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
      ),
      "parse_create_table called on non-CREATE/REPLACE token"
    );

    // [1] prefix modifiers
    D::parse_create_table_prefix_modifier(self);

    // TABLE
    let table_peek = D::peek_next_significant_token(self);
    let table_kind = table_peek.kind;
    let table_start = table_peek.string.start_byte_offset;
    let table_end = table_peek.string.end_byte_offset;
    if table_kind == OreqlSyntaxKind::KeywordTable {
      D::eat_next_significant_token(self);
    } else {
      self.emit_error(
        OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" },
        table_start,
        table_end,
      );
    }

    // [2] postfix modifiers
    D::parse_create_table_postfix_modifier(self);

    // name
    D::parse_table_reference(self);

    // [3] post-name
    D::parse_create_table_post_name(self);

    // dispatch
    if config.ctas_support.contains(CtasSupport::ALLOWED_AS_SCHEMA)
      && self.is_ctas_start::<D>(config.ctas_support)
    {
      D::parse_create_table_as(self);
    } else if D::peek_next_significant_token(self).kind == OreqlSyntaxKind::LParen {
      D::parse_create_table_schema(self);
    } else {
      self.parse_create_table_copy_clause::<D>(config.copy_clauses);
    }

    // [4] post-body
    D::parse_create_table_post_body(self);

    let node = self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
    D::parse_create_table_check_conflict_groups(self, node);
  }

  /// Check if the current position starts a CTAS clause (`[AS] SELECT/WITH/VALUES/FROM/(SELECT ...)`)
  #[inline]
  fn is_ctas_start<D: DialectParser>(&mut self, ctas_support: CtasSupport) -> bool {
    let kind = D::peek_next_significant_token(self).kind;
    if kind == OreqlSyntaxKind::KeywordAs {
      return true;
    }
    if !ctas_support.contains(CtasSupport::OPTIONAL_AS) {
      return false;
    }
    match kind {
      OreqlSyntaxKind::KeywordSelect
      | OreqlSyntaxKind::KeywordWith
      | OreqlSyntaxKind::KeywordValues
      | OreqlSyntaxKind::KeywordFrom => true,
      OreqlSyntaxKind::LParen => {
        // Peek past `(` to distinguish `(SELECT ...)` / `(WITH ...)` / `((...) ...)` from a column schema
        let mut index = 0usize;
        let mut seen_lparen = false;
        loop {
          let next = D::peek_nth_token(self, index).kind;
          index += 1;
          if next.is_trivia_group() {
            continue;
          }
          if !seen_lparen {
            seen_lparen = true;
            continue;
          }
          return matches!(
            next,
            OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith | OreqlSyntaxKind::LParen
          );
        }
      }
      _ => false,
    }
  }

  /// Check for conflicting modifier/property groups in a `CREATE TABLE` statement
  #[inline]
  pub fn parse_create_table_check_conflict_groups(
    &mut self,
    config: &CreateTableConflictGroupsConfig,
    node_id: OreqlSyntaxNodeId,
  ) {
    self.check_conflict_groups(config.conflict_groups, node_id);
  }

  /// Schema path: `(columns) [post_schema] [[AS] query]`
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
    if config
      .ctas_support
      .contains(CtasSupport::ALLOWED_AFTER_SCHEMA)
      && self.is_ctas_start::<D>(config.ctas_support)
    {
      D::parse_create_table_as(self);
    }
  }

  /// CTAS path: `[AS] [post_alias] { query | table_name }`
  #[inline]
  pub fn parse_create_table_as<D: DialectParser>(&mut self) {
    let has_as = D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordAs;
    if has_as {
      D::eat_next_significant_token(self); // consume AS
      D::parse_create_table_post_alias(self);
    }
    match D::peek_next_significant_token(self).kind {
      OreqlSyntaxKind::KeywordSelect
      | OreqlSyntaxKind::KeywordWith
      | OreqlSyntaxKind::KeywordValues
      | OreqlSyntaxKind::KeywordFrom
      | OreqlSyntaxKind::LParen => D::parse_dml_query_statement(self),
      _ if has_as => D::parse_table_reference(self),
      _ => {}
    }
  }

  /// Copy clause path: `LIKE other_table [INCLUDING|EXCLUDING opt]...` | `[SHALLOW] CLONE other_table` | `COPY other_table`
  #[inline]
  fn parse_create_table_copy_clause<D: DialectParser>(
    &mut self,
    copy_clauses: &SyntaxDispatchTable<CreateTableStatementConflictGroup>,
  ) {
    let Some((_, keyword_count)) = copy_clauses.match_prefix::<D>(self) else {
      return;
    };
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    let is_like = keyword_count == 1
      && D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordLike;
    for _ in 0..keyword_count {
      D::eat_next_significant_token(self);
    }
    D::parse_table_reference(self);
    if is_like {
      while matches!(
        D::peek_next_significant_token(self).kind,
        OreqlSyntaxKind::KeywordIncluding | OreqlSyntaxKind::KeywordExcluding
      ) {
        D::eat_next_significant_token(self); // INCLUDING / EXCLUDING
        let option = D::peek_next_significant_token(self);
        let option_kind = option.kind;
        let option_start = option.string.start_byte_offset;
        let option_end = option.string.end_byte_offset;
        if matches!(
          option_kind,
          OreqlSyntaxKind::Eof
            | OreqlSyntaxKind::Semicolon
            | OreqlSyntaxKind::CustomStatementDelimiter
            | OreqlSyntaxKind::RParen
        ) {
          self.emit_error(
            OreqlDiagnosticKind::ExpectedIdentifier,
            option_start,
            option_end,
          );
          break;
        }
        D::eat_next_significant_token(self);
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::TableCopyClause);
  }

  /* Config-driven positions */

  /// Parse prefix modifiers before `TABLE`, e.g `OR REPLACE MULTISET GLOBAL TEMPORARY`
  #[inline]
  pub fn parse_create_table_prefix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePrefixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.modifiers);
  }

  /// Parse postfix modifiers after `TABLE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_table_postfix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePostfixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.modifiers);
  }

  /// Parse post-name properties before body dispatch
  #[inline]
  pub fn parse_create_table_post_name<D: DialectParser>(
    &mut self,
    config: &CreateTablePostNameConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  /// Parse post-schema properties after `(columns)`
  #[inline]
  pub fn parse_create_table_post_schema<D: DialectParser>(
    &mut self,
    config: &CreateTablePostSchemaConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  /// Parse post-alias properties between `AS` and the CTAS query
  #[inline]
  pub fn parse_create_table_post_alias<D: DialectParser>(
    &mut self,
    config: &CreateTablePostAliasConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  /// Parse post-body properties after schema, CTAS, or copy clause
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
  use crate::tests::utils::TestBaseDialect;
  use crate::types::OreqlStringPool;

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
  fn create_table_multiset_volatile() {
    assert_tree!(
      "CREATE MULTISET VOLATILE TABLE t (id INT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMultiset "MULTISET")
  (Whitespace " ")
  (KeywordVolatile "VOLATILE")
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
  fn create_table_like_including_excluding() {
    assert_tree!(
      "CREATE TABLE t LIKE other INCLUDING DEFAULTS EXCLUDING CONSTRAINTS",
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
      (Identifier "other"))
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "DEFAULTS")
    (Whitespace " ")
    (KeywordExcluding "EXCLUDING")
    (Whitespace " ")
    (Identifier "CONSTRAINTS")))"#
    );
  }

  #[test]
  fn create_table_shallow_clone_and_copy() {
    assert_tree!(
      "CREATE TABLE t SHALLOW CLONE other",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordShallow "SHALLOW")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
    );

    assert_tree!(
      "CREATE TABLE t COPY other",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordCopy "COPY")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
    );
  }

  #[test]
  fn create_table_as_table_reference() {
    assert_tree!(
      "CREATE TABLE t AS other",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#
    );
  }

  #[test]
  fn create_table_conflicting_modifiers() {
    // GLOBAL and LOCAL both belong to VISIBILITY_SCOPE
    let pool = OreqlStringPool::new("CREATE GLOBAL LOCAL TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }

  #[test]
  fn create_table_set_multiset_conflict() {
    // SET and MULTISET both belong to ROW_MULTIPLICITY
    let pool = OreqlStringPool::new("CREATE SET MULTISET TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }

  #[test]
  fn create_table_multiple_conflicts_reported() {
    // GLOBAL/LOCAL (VISIBILITY_SCOPE) and TEMP/VOLATILE (STORAGE_PERSISTENCE) are two distinct conflicts
    let pool = OreqlStringPool::new("CREATE GLOBAL LOCAL TEMP VOLATILE TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 2);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
    assert_eq!(
      ctx.diagnostics[1].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }

  #[test]
  fn create_table_non_conflicting_modifiers() {
    // OR REPLACE (REPLACEMENT_ACTION), MULTISET (ROW_MULTIPLICITY), GLOBAL (VISIBILITY_SCOPE), TEMPORARY (STORAGE_PERSISTENCE)
    let pool = OreqlStringPool::new("CREATE OR REPLACE MULTISET GLOBAL TEMPORARY TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.is_empty());
  }

  #[test]
  fn create_table_or_replace_if_not_exists_conflict() {
    // OR REPLACE (prefix) and IF NOT EXISTS (postfix) both belong to REPLACEMENT_ACTION
    let pool = OreqlStringPool::new("CREATE OR REPLACE TABLE IF NOT EXISTS t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }

  #[test]
  fn create_table_unrecognized_prefix_modifier_emits_diagnostic() {
    // Unknown prefix modifier before TABLE should emit ExpectedKeyword("TABLE") instead of panicking
    let pool = OreqlStringPool::new("CREATE UNKNOWN TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.iter().any(|diagnostic| {
      diagnostic.kind == crate::OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" }
    }));
  }
}
