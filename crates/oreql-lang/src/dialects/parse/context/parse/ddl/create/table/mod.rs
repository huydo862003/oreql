mod column;
mod constraint;

pub use column::{ColumnConstraintsConfig, ColumnGeneratedConstraintConfig};
pub use constraint::TableConstraintsConfig;

use oreql_utils::TrieMap;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::dialects::parse::parser_config::CtasSupport;
use crate::types::SyntaxDispatchTable;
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
    if !self.eat_if::<D>(OreqlSyntaxKind::KeywordTable) {
      self.synchronize_to_table_keyword::<D>();
      self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    }

    // [2] postfix modifiers
    D::parse_create_table_postfix_modifier(self);

    // name
    D::parse_table_reference(self);

    // [3] post-name
    D::parse_create_table_post_name(self);

    // dispatch
    if config.ctas_support.contains(CtasSupport::ALLOWED_AS_SCHEMA)
      && self.is_ctas_start_after::<D>(config.ctas_support, 0)
    {
      D::parse_create_table_as(self);
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_create_table_schema(self);
      D::parse_create_table_post_schema(self);
      if config
        .ctas_support
        .contains(CtasSupport::ALLOWED_AFTER_SCHEMA)
        && self.is_ctas_start_after::<D>(config.ctas_support, 0)
      {
        D::parse_create_table_as(self);
      }
    } else {
      self.parse_create_table_copy_clause::<D>(config.copy_clauses);
    }

    // [4] post-body
    D::parse_create_table_post_body(self);

    // Recover any trailing unrecognized tokens on this statement
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter | OreqlSyntaxKind::Eof
    ) {
      self.synchronize_create_table_tail::<D>();
    }

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
  }

  /// Synchronize past unexpected prefix tokens until `TABLE` (or statement boundary)
  #[inline]
  fn synchronize_to_table_keyword<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(
      OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" },
      |kind| kind == OreqlSyntaxKind::KeywordTable,
    );
  }

  /// Synchronize past trailing unexpected tokens after a `CREATE TABLE` body until statement boundary
  #[inline]
  fn synchronize_create_table_tail<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(OreqlDiagnosticKind::UnexpectedToken, |_| false);
  }

  /// Schema path: `(column_or_constraint, ...)`
  #[inline]
  pub fn parse_create_table_schema<D: DialectParser>(&mut self, config: &CreateTableSchemaConfig) {
    let is_cta = config
      .ctas_support
      .contains(CtasSupport::ALLOWED_AFTER_SCHEMA)
      && self.is_schema_followed_by_ctas::<D>(config.ctas_support);

    self.eat_next_significant_token::<D>(); // consume LParen
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter
        | OreqlSyntaxKind::Eof
    ) {
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLike) {
        self.parse_create_table_copy_clause::<D>(config.copy_clauses);
      } else if let Some((parse_fn, _)) =
        self.walk_trie_prefix_from::<D, _>(config.table_constraints, 0)
      {
        parse_fn(self);
      } else if is_cta {
        D::parse_cta_column_definition(self);
      } else {
        D::parse_non_cta_column_definition(self);
      }

      if !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_schema_item::<D>();
      }

      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// Peek past the balanced `(...)` schema list (and any post-schema properties) to check if a CTAS clause follows
  #[inline]
  fn is_schema_followed_by_ctas<D: DialectParser>(&mut self, ctas_support: CtasSupport) -> bool {
    let mut index = 0usize;
    let mut schema_depth = 0usize;
    let mut closed_schema = false;
    loop {
      let token_kind = self.peek_nth_significant_token::<D>(index).kind;
      index += 1;
      match token_kind {
        OreqlSyntaxKind::LParen => schema_depth += 1,
        OreqlSyntaxKind::RParen => {
          schema_depth = schema_depth.saturating_sub(1);
          if schema_depth == 0 {
            closed_schema = true;
            break;
          }
        }
        OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter => break,
        _ => {}
      }
    }

    if !closed_schema {
      return false;
    }
    if self.is_ctas_start_after::<D>(ctas_support, index) {
      return true;
    }

    // Scan beyond `)` past post-schema properties until statement boundary
    let mut tail_depth = 0usize;
    let mut prev_kind = OreqlSyntaxKind::RParen;
    loop {
      let token_kind = self.peek_nth_significant_token::<D>(index).kind;
      if matches!(
        token_kind,
        OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        return false;
      }
      if tail_depth == 0 && token_kind != OreqlSyntaxKind::KeywordAs {
        let support = if prev_kind == OreqlSyntaxKind::KeywordAs {
          ctas_support.union(CtasSupport::OPTIONAL_AS)
        } else {
          ctas_support
        };
        if self.is_ctas_start_after::<D>(support, index) {
          return true;
        }
      }
      match token_kind {
        OreqlSyntaxKind::LParen => tail_depth += 1,
        OreqlSyntaxKind::RParen => tail_depth = tail_depth.saturating_sub(1),
        _ => {}
      }
      prev_kind = token_kind;
      index += 1;
    }
  }

  /// Synchronize past unexpected tokens inside `CREATE TABLE (...)` until `,` or `)`
  #[inline]
  fn synchronize_schema_item<D: DialectParser>(&mut self) {
    self.synchronize_until::<D>(OreqlDiagnosticKind::UnexpectedToken, |kind| {
      matches!(kind, OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen)
    });
  }

  /// CTAS path: `[AS] [post_alias] { query | table_name }`
  #[inline]
  pub fn parse_create_table_as<D: DialectParser>(&mut self) {
    let has_as = self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    if has_as {
      D::parse_create_table_post_alias(self);
    }
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordSelect
      | OreqlSyntaxKind::KeywordWith
      | OreqlSyntaxKind::KeywordValues
      | OreqlSyntaxKind::KeywordFrom
      | OreqlSyntaxKind::LParen => D::parse_dml_query_statement(self),
      _ if has_as => D::parse_table_reference(self),
      _ => {}
    }
  }

  /* Config-driven positions */

  /// Parse prefix modifiers before `TABLE`, e.g `OR REPLACE MULTISET GLOBAL TEMPORARY`
  #[inline]
  pub fn parse_create_table_prefix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePrefixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D>(config.modifiers);
  }

  /// Parse postfix modifiers after `TABLE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_table_postfix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePostfixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D>(config.modifiers);
  }

  /// Parse post-name properties before body dispatch
  #[inline]
  pub fn parse_create_table_post_name<D: DialectParser>(
    &mut self,
    config: &CreateTablePostNameConfig,
  ) {
    self.parse_with_dispatch_table::<D>(config.properties);
  }

  /// Parse post-schema properties after `(columns)`
  #[inline]
  pub fn parse_create_table_post_schema<D: DialectParser>(
    &mut self,
    config: &CreateTablePostSchemaConfig,
  ) {
    self.parse_with_dispatch_table::<D>(config.properties);
  }

  /// Parse post-alias properties between `AS` and the CTAS query
  #[inline]
  pub fn parse_create_table_post_alias<D: DialectParser>(
    &mut self,
    config: &CreateTablePostAliasConfig,
  ) {
    self.parse_with_dispatch_table::<D>(config.properties);
  }

  /// Parse post-body properties after schema, CTAS, or copy clause
  #[inline]
  pub fn parse_create_table_post_body<D: DialectParser>(
    &mut self,
    config: &CreateTablePostBodyConfig,
  ) {
    self.parse_with_dispatch_table::<D>(config.properties);
  }

  /* Private helpers */

  /// Check if the `start_index`-th significant token starts a CTAS clause (`[AS] SELECT/WITH/VALUES/FROM/(SELECT ...)`)
  #[inline]
  fn is_ctas_start_after<D: DialectParser>(
    &mut self,
    ctas_support: CtasSupport,
    start_index: usize,
  ) -> bool {
    let kind = self.peek_nth_significant_token::<D>(start_index).kind;
    if kind == OreqlSyntaxKind::KeywordAs {
      return true;
    }
    if !ctas_support.contains(CtasSupport::OPTIONAL_AS) {
      return false;
    }
    match kind {
      OreqlSyntaxKind::KeywordSelect
      | OreqlSyntaxKind::KeywordValues
      | OreqlSyntaxKind::KeywordFrom => true,
      OreqlSyntaxKind::KeywordWith => !matches!(
        self.peek_nth_significant_token::<D>(start_index + 1).kind,
        OreqlSyntaxKind::LParen | OreqlSyntaxKind::KeywordNo | OreqlSyntaxKind::Eof
      ),
      OreqlSyntaxKind::LParen => matches!(
        self.peek_nth_significant_token::<D>(start_index + 1).kind,
        OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith | OreqlSyntaxKind::LParen
      ),
      _ => false,
    }
  }

  /// Copy clause path: `LIKE other_table [INCLUDING|EXCLUDING opt]...` | `[SHALLOW] CLONE other_table` | `COPY other_table`
  #[inline]
  fn parse_create_table_copy_clause<D: DialectParser>(
    &mut self,
    copy_clauses: &SyntaxDispatchTable,
  ) {
    let Some((_, keyword_count)) = copy_clauses.match_prefix::<D>(self) else {
      return;
    };
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    let is_like =
      keyword_count == 1 && self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLike);
    for _ in 0..keyword_count {
      self.eat_next_significant_token::<D>();
    }
    D::parse_table_reference(self);
    if is_like {
      while matches!(
        self.next_significant_kind::<D>(),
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
}

/* Per-method config wrappers */
pub struct CreateTableConfig<'a> {
  pub ctas_support: CtasSupport,
  pub copy_clauses: &'a SyntaxDispatchTable,
}

pub struct CreateTableSchemaConfig<'a> {
  pub ctas_support: CtasSupport,
  pub copy_clauses: &'a SyntaxDispatchTable,
  pub table_constraints: &'a TrieMap<OreqlSyntaxKind, fn(&mut ParserContext<'_>)>,
}

pub struct CreateTablePrefixModifierConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
}

pub struct CreateTablePostfixModifierConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
}

pub struct CreateTablePostNameConfig<'a> {
  pub properties: &'a SyntaxDispatchTable,
}

pub struct CreateTablePostSchemaConfig<'a> {
  pub properties: &'a SyntaxDispatchTable,
}

pub struct CreateTablePostAliasConfig<'a> {
  pub properties: &'a SyntaxDispatchTable,
}

pub struct CreateTablePostBodyConfig<'a> {
  pub properties: &'a SyntaxDispatchTable,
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
  fn create_table_column_named_like_modifier() {
    let pool = OreqlStringPool::new("CREATE GLOBAL TABLE t (local INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.is_empty());
  }

  #[test]
  fn create_table_multiple_modifiers() {
    let pool = OreqlStringPool::new("CREATE OR REPLACE MULTISET GLOBAL TEMPORARY TABLE t (a INT)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert!(ctx.diagnostics.is_empty());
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
  fn create_table_cta_optional_column_types() {
    assert_tree!(
      "CREATE TABLE t (a, b NOT NULL, c INT DEFAULT 1) AS other",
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
    (Identifier "a"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (Whitespace " ")
      (Number "1")))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#,
      vec![]
    );
  }

  #[test]
  fn create_table_non_cta_requires_column_types() {
    assert_tree!(
      "CREATE TABLE t (a, b)",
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
    (Identifier "a")
    (DataType))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType))
  (RParen ")"))"#,
      vec![
        crate::OreqlDiagnosticKind::ExpectedIdentifier,
        crate::OreqlDiagnosticKind::ExpectedIdentifier,
      ]
    );
  }

  #[test]
  fn create_table_schema_ctas_lookahead_beyond_rparen() {
    // Post-schema `WITH (k = 1)` WITHOUT a query -> non-CTAS (emits missing column type errors)
    let pool = OreqlStringPool::new("CREATE TABLE t (a, b) WITH (k = 1)");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .filter(|diag| diag.kind == crate::OreqlDiagnosticKind::ExpectedIdentifier)
        .count(),
      2
    );

    // Post-schema `STORED AS PARQUET` -> non-CTAS (emits missing column type errors)
    let pool = OreqlStringPool::new("CREATE TABLE t (a, b) STORED AS PARQUET");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .filter(|diag| diag.kind == crate::OreqlDiagnosticKind::ExpectedIdentifier)
        .count(),
      2
    );
  }
}
