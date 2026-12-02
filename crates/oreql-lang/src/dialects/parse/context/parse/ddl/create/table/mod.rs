mod column;
mod constraint;

pub use column::{
  ColumnConstraintsConfig, ColumnDefinitionConflictGroupsConfig, ColumnGeneratedConstraintConfig,
};
pub use constraint::TableConstraintsConfig;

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
    let (create_kind, _) = self.eat_next_significant_token::<D>();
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
    if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::KeywordTable {
      self.eat_next_significant_token::<D>();
    } else {
      self.synchronize_to_table_keyword::<D>();
      if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::KeywordTable {
        self.eat_next_significant_token::<D>();
      }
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
    } else if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::LParen {
      D::parse_create_table_schema(self);
    } else {
      self.parse_create_table_copy_clause::<D>(config.copy_clauses);
    }

    // [4] post-body
    D::parse_create_table_post_body(self);

    // Recover any trailing unrecognized tokens on this statement
    if !matches!(
      self.peek_next_significant_token::<D>().kind,
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter | OreqlSyntaxKind::Eof
    ) {
      self.synchronize_create_table_tail::<D>();
    }

    let node = self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
    D::parse_create_table_check_conflict_groups(self, node);
  }

  /// Check if the current position starts a CTAS clause (`[AS] SELECT/WITH/VALUES/FROM/(SELECT ...)`)
  #[inline]
  fn is_ctas_start<D: DialectParser>(&mut self, ctas_support: CtasSupport) -> bool {
    let kind = self.peek_next_significant_token::<D>().kind;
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
          let next = self.peek_nth_token::<D>(index).kind;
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

  /// Schema path: `(column_or_constraint, ...) [post_schema] [[AS] query]`
  #[inline]
  pub fn parse_create_table_schema<D: DialectParser>(&mut self, config: &CreateTableSchemaConfig) {
    self.eat_next_significant_token::<D>(); // consume LParen
    while !matches!(
      self.peek_next_significant_token::<D>().kind,
      OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::KeywordLike {
        self.parse_create_table_copy_clause::<D>(config.copy_clauses);
      } else if let Some((parse_fn, _)) =
        self.match_trie_prefix_at::<D, _>(config.table_constraints, 0)
      {
        parse_fn(self);
      } else {
        D::parse_column_definition(self);
      }

      if !matches!(
        self.peek_next_significant_token::<D>().kind,
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_schema_item::<D>();
      }

      if self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::Comma {
        self.eat_next_significant_token::<D>();
      } else {
        break;
      }
    }
    let close = self.peek_next_significant_token::<D>();
    let close_kind = close.kind;
    let close_start = close.string.start_byte_offset;
    let close_end = close.string.end_byte_offset;
    if close_kind == OreqlSyntaxKind::RParen {
      self.eat_next_significant_token::<D>(); // consume RParen
    } else {
      self.emit_error(
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
        close_start,
        close_end,
      );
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

  /// Synchronize past unexpected prefix tokens until `TABLE` (or statement boundary)
  #[inline]
  fn synchronize_to_table_keyword<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" },
      |kind| kind == OreqlSyntaxKind::KeywordTable,
    );
  }

  /// Synchronize past unexpected tokens inside `CREATE TABLE (...)` until `,` or `)`
  #[inline]
  fn synchronize_schema_item<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(OreqlDiagnosticKind::UnexpectedToken, |kind| {
      matches!(kind, OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen)
    });
  }

  /// Synchronize past trailing unexpected tokens after a `CREATE TABLE` body until statement boundary
  #[inline]
  fn synchronize_create_table_tail<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(OreqlDiagnosticKind::UnexpectedToken, |_| false);
  }

  /// CTAS path: `[AS] [post_alias] { query | table_name }`
  #[inline]
  pub fn parse_create_table_as<D: DialectParser>(&mut self) {
    let has_as = self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::KeywordAs;
    if has_as {
      self.eat_next_significant_token::<D>(); // consume AS
      D::parse_create_table_post_alias(self);
    }
    match self.peek_next_significant_token::<D>().kind {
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
      && self.peek_next_significant_token::<D>().kind == OreqlSyntaxKind::KeywordLike;
    for _ in 0..keyword_count {
      self.eat_next_significant_token::<D>();
    }
    D::parse_table_reference(self);
    if is_like {
      while matches!(
        self.peek_next_significant_token::<D>().kind,
        OreqlSyntaxKind::KeywordIncluding | OreqlSyntaxKind::KeywordExcluding
      ) {
        self.eat_next_significant_token::<D>(); // INCLUDING / EXCLUDING
        let option = self.peek_next_significant_token::<D>();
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
        self.eat_next_significant_token::<D>();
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

pub struct CreateTableSchemaConfig<'a> {
  pub ctas_support: CtasSupport,
  pub copy_clauses: &'a SyntaxDispatchTable<CreateTableStatementConflictGroup>,
  pub table_constraints: &'a TrieMap<OreqlSyntaxKind, fn(&mut ParserContext<'_>)>,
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
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_columns_and_constraints() {
    assert_tree!(
      "CREATE TABLE users (id INT PRIMARY KEY AUTO_INCREMENT, name VARCHAR(255) NOT NULL DEFAULT 'anon', email TEXT UNIQUE, CONSTRAINT fk_org FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE, CHECK (id > 0))",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY"))
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoIncrement "AUTO_INCREMENT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (Number "255")
        (RParen ")")))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (Whitespace " ")
      (String "'anon'")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (Comma ",")
  (NamedConstraint
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_org")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (Identifier "org_id")
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (TableReference
          (Whitespace " ")
          (Identifier "orgs"))
        (LParen "(")
        (Identifier "id")
        (RParen ")")
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))))
  (Comma ",")
  (CheckConstraint
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "0")
    (RParen ")"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_inline_like_and_index() {
    assert_tree!(
      "CREATE TABLE t (LIKE other INCLUDING DEFAULTS, id INT, INDEX idx_id (id))",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "DEFAULTS"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (IndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx_id")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_generated_and_identity() {
    assert_tree!(
      "CREATE TABLE t (id INT GENERATED ALWAYS AS IDENTITY, full_name TEXT GENERATED ALWAYS AS (first_name) STORED)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (IdentityConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "full_name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (GeneratedConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "first_name")
      (RParen ")")
      (Whitespace " ")
      (KeywordStored "STORED")))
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
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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
  fn create_table_column_named_like_modifier_does_not_conflict() {
    // Column named `local` inside ColumnDefinition must not conflict with `GLOBAL`
    let pool = OreqlStringPool::new("CREATE GLOBAL TABLE t (local INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.is_empty());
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
  fn create_table_unrecognized_prefix_modifier_recovers_to_table() {
    // Unknown prefix modifier before TABLE is wrapped in ErrorNode, then TABLE t (a INT) still parses
    let pool = OreqlStringPool::new("CREATE UNKNOWN TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" }
    );

    assert_tree!(
      "CREATE UNKNOWN TABLE t (a INT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (ErrorNode
    (Whitespace " ")
    (KeywordUnknown "UNKNOWN"))
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_schema_recovers_from_unexpected_tokens() {
    let pool = OreqlStringPool::new("CREATE TABLE t (id INT ???, name TEXT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::UnexpectedToken
    );

    assert_tree!(
      "CREATE TABLE t (id INT ???, name TEXT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (ErrorNode
    (Whitespace " ")
    (DQuestion "??")
    (Question "?"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_schema_unclosed_paren_emits_diagnostic() {
    let pool = OreqlStringPool::new("CREATE TABLE t (id INT");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" }
    );
  }

  #[test]
  fn create_table_column_list_recovers_from_unexpected_tokens() {
    let pool = OreqlStringPool::new("CREATE TABLE t (PRIMARY KEY (a ???, b))");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::UnexpectedToken
    );

    assert_tree!(
      "CREATE TABLE t (PRIMARY KEY (a ???, b))",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (PrimaryKeyConstraint
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (ErrorNode
      (Whitespace " ")
      (DQuestion "??")
      (Question "?"))
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_trailing_garbage_wrapped_in_error_node() {
    let pool = OreqlStringPool::new("CREATE TABLE t (id INT) GARBAGE ???");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::UnexpectedToken
    );

    assert_tree!(
      "CREATE TABLE t (id INT) GARBAGE ???",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (ErrorNode
    (Whitespace " ")
    (Identifier "GARBAGE")
    (Whitespace " ")
    (DQuestion "??")
    (Question "?")))"#
    );
  }

  #[test]
  fn create_unknown_object_wrapped_in_error_node() {
    let pool = OreqlStringPool::new("CREATE UNKNOWN_THING foo");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ExpectedStatement
    );

    assert_tree!(
      "CREATE UNKNOWN_THING foo",
      r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "UNKNOWN_THING")
  (Whitespace " ")
  (Identifier "foo"))"#
    );
  }

  #[test]
  fn create_table_column_conflicting_constraints() {
    // NOT NULL and NULL both belong to ColumnDefinitionConflictGroup::NULLABILITY
    let pool = OreqlStringPool::new("CREATE TABLE t (a INT NOT NULL NULL)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );

    // DEFAULT and GENERATED both belong to ColumnDefinitionConflictGroup::VALUE_GENERATION
    let pool =
      OreqlStringPool::new("CREATE TABLE t (a INT DEFAULT 1 GENERATED ALWAYS AS (2) STORED)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );

    // NamedConstraint wrapping NOT NULL also conflicts with NULL
    let pool = OreqlStringPool::new("CREATE TABLE t (a INT CONSTRAINT nn NOT NULL NULL)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(ctx.diagnostics.len(), 1);
    assert_eq!(
      ctx.diagnostics[0].kind,
      crate::OreqlDiagnosticKind::ConflictingModifiers
    );
  }
}
