use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{
  DialectParserConfig, DialectTokenizerConfig, KeyConstraintConfig, KeyConstraintFeatures,
};
use crate::tests::utils::{TestBaseDialect, render_sexpr};
use crate::types::{
  AstNode, CharacterSetProperty, CreateTableStatement, ExcludeConstraint, NotNullConstraint,
  OreqlStringPool, PartitionBoundProperty, PrimaryKeyConstraint, ReferencesConstraint,
  SyntaxDispatchEntry, SyntaxDispatchTable, TablePropertyGroup, UniqueConstraint, UsingProperty,
};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind, assert_tree};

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
        (NumberLiteral
          (Number "255"))
        (RParen ")")))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (StringLiteral
        (Whitespace " ")
        (String "'anon'"))))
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
  (ForeignKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "fk_org"))
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "org_id")))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "orgs"))
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "id")))
      (RParen ")")
      (OnDeleteAction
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (ColumnReference
          (Identifier "id"))
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (RParen ")")))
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
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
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
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "first_name"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}

/// Bare `AS (expr) [STORED|VIRTUAL]` computed column without `GENERATED` prefix
#[test]
fn create_table_bare_as_computed_column() {
  assert_tree!(
    "CREATE TABLE t (full_name TEXT AS (first_name) VIRTUAL)",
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
    (Identifier "full_name")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (GeneratedConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (ColumnReference
          (Identifier "first_name"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordVirtual "VIRTUAL")))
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
    OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" }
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
    OreqlDiagnosticKind::UnexpectedToken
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
    OreqlDiagnosticKind::ExpectedToken { expected: ")" }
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
    OreqlDiagnosticKind::UnexpectedToken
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
    (OrderedExpression
      (ColumnReference
        (Identifier "a")))
    (ErrorNode
      (Whitespace " ")
      (DQuestion "??")
      (Question "?"))
    (Comma ",")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "b")))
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
    OreqlDiagnosticKind::UnexpectedToken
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
    OreqlDiagnosticKind::ExpectedStatement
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
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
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
      OreqlDiagnosticKind::ExpectedIdentifier,
      OreqlDiagnosticKind::ExpectedIdentifier,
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
      .filter(|diag| diag.kind == OreqlDiagnosticKind::ExpectedIdentifier)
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
      .filter(|diag| diag.kind == OreqlDiagnosticKind::ExpectedIdentifier)
      .count(),
    2
  );
}

#[test]
fn create_table_like_parenthesized() {
  assert_tree!(
    "CREATE TABLE t LIKE (other)",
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
    (Whitespace " ")
    (LParen "(")
    (TableReference
      (Identifier "other"))
    (RParen ")")))"#,
    vec![]
  );
}

#[test]
fn create_table_as_table_and_bare_table() {
  assert_tree!(
    "CREATE TABLE t AS TABLE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );

  assert_tree!(
    "CREATE TABLE t TABLE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "other")))"#,
    vec![]
  );
}

#[test]
fn create_table_as_clone_of_and_deep_clone() {
  assert_tree!(
    "CREATE TABLE t AS CLONE OF other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (Whitespace " ")
    (KeywordOf "OF")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#,
    vec![]
  );

  assert_tree!(
    "CREATE TABLE t DEEP CLONE other",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordDeep "DEEP")
    (Whitespace " ")
    (KeywordClone "CLONE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#,
    vec![]
  );
}

#[test]
fn create_table_with_data_and_with_no_data() {
  assert_tree!(
    "CREATE TABLE t AS other WITH NO DATA",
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
    (Identifier "other"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordData "DATA"))"#,
    vec![]
  );

  assert_tree!(
    "CREATE TABLE t AS other WITH DATA",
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
    (Identifier "other"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordData "DATA"))"#,
    vec![]
  );
}

#[test]
fn create_table_as_parenthesized_query() {
  struct StubQueryDialect;
  impl DialectParser for StubQueryDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectParserConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
    fn parse_dml_query_statement(context: &mut ParserContext<'_>) {
      context.builder.start_node();
      let mut depth = 0usize;
      while !matches!(
        context.next_significant_kind::<Self>(),
        OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        let kind = context.next_significant_kind::<Self>();
        if depth == 0 && kind == OreqlSyntaxKind::KeywordWith {
          break;
        }
        if kind == OreqlSyntaxKind::LParen {
          depth += 1;
        } else if kind == OreqlSyntaxKind::RParen {
          depth = depth.saturating_sub(1);
        }
        context.eat_next_significant_token::<Self>();
        if depth == 0 && kind == OreqlSyntaxKind::RParen {
          break;
        }
      }
      context
        .builder
        .finish_node(OreqlSyntaxKind::SelectStatement);
    }
  }

  let parse_with_stub = |sql: &str| {
    let pool = OreqlStringPool::new(sql);
    let mut ctx = ParserContext::new(&pool);
    StubQueryDialect::parse_statement(&mut ctx);
    let tree = ctx.builder.finish();
    let diags: Vec<_> = ctx.diagnostics.into_iter().map(|d| d.kind).collect();
    (
      render_sexpr(tree.root(), &pool, 0),
      diags,
    )
  };

  // CREATE TABLE t AS (SELECT 1) WITH NO DATA
  let (tree, diags) = parse_with_stub("CREATE TABLE t AS (SELECT 1) WITH NO DATA");
  assert!(diags.is_empty());
  assert_eq!(
    tree,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (RParen ")"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordData "DATA"))"#
  );

  // CREATE TABLE t (SELECT 1) (OPTIONAL_AS without schema)
  let (tree, diags) = parse_with_stub("CREATE TABLE t (SELECT 1)");
  assert!(diags.is_empty());
  assert_eq!(
    tree,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (RParen ")")))"#
  );

  // CREATE TABLE t (a, b) AS (SELECT 1, 2) (untyped CTAS schema + parenthesized query)
  let (tree, diags) = parse_with_stub("CREATE TABLE t (a, b) AS (SELECT 1, 2)");
  assert!(diags.is_empty());
  assert_eq!(
    tree,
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
    (Identifier "b"))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (Whitespace " ")
    (LParen "(")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Number "1")
    (Comma ",")
    (Whitespace " ")
    (Number "2")
    (RParen ")")))"#
  );
}

#[test]
fn create_table_properties() {
  // MySQL properties
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci AUTO_INCREMENT=10 COMMENT='users'",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // Postgres / warehouse properties
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT) INHERITS (p1, p2) PARTITION BY RANGE(id) TABLESPACE fast WITH (fillfactor = 70) ON COMMIT PRESERVE ROWS",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // Hive / BigQuery / SQLite properties
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT) CLUSTER BY id STORED AS PARQUET LOCATION '/data' OPTIONS (description = 'x') WITHOUT ROWID STRICT",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
}

#[test]
fn create_table_constraint_modifiers_and_diagnostics() {
  // Column & table constraint modifiers
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT PRIMARY KEY DESC ON CONFLICT ABORT VISIBLE OPTIONS (desc = 'id'), u INT REFERENCES users(id) MATCH FULL ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED, UNIQUE NULLS NOT DISTINCT (u) INCLUDE (id) NOT ENFORCED, CHECK (id > 0) NO INHERIT, EXCLUDE USING gist (id), FULLTEXT INDEX ft_idx ((id)) USING BTREE)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // `REFERENCES` with `ON CONFLICT` and PostgreSQL 15+ `SET NULL (cols)` / `SET DEFAULT (cols)`
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (a INT REFERENCES parent(id) ON CONFLICT ABORT, b INT REFERENCES parent(id) ON DELETE SET NULL (a, b) ON UPDATE SET DEFAULT (a))",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // Missing `(` on table-level PRIMARY KEY emits ExpectedToken("(")
  let pool = OreqlStringPool::new("CREATE TABLE t (PRIMARY KEY)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx.diagnostics.iter().map(|d| &d.kind).collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedToken { expected: "(" }]
  );

  // Empty `CONSTRAINT name` emits UnexpectedToken
  let pool = OreqlStringPool::new("CREATE TABLE t (CONSTRAINT c1)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx.diagnostics.iter().map(|d| &d.kind).collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn create_table_alternate_forms() {
  // FOREIGN / HYBRID / EVENT / SHARED prefix modifiers
  let pool = OreqlStringPool::new("CREATE FOREIGN TABLE t (a INT)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // Typed table `OF type_name`
  assert_tree!(
    "CREATE TABLE t OF my_type",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (TypeReference
      (Whitespace " ")
      (Identifier "my_type"))))"#,
    vec![]
  );

  // Declarative partitioning `PARTITION OF parent FOR VALUES FROM (...) TO (...)`
  let pool = OreqlStringPool::new("CREATE TABLE t PARTITION OF parent FOR VALUES FROM (1) TO (10)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // `PARTITION OF parent DEFAULT`
  let pool = OreqlStringPool::new("CREATE TABLE t PARTITION OF parent DEFAULT");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // `CLONE other AT (...)` and `CLONE other BEFORE (...)`
  let pool = OreqlStringPool::new("CREATE TABLE t CLONE other AT (OFFSET => -60)");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  let pool = OreqlStringPool::new("CREATE TABLE t CLONE other BEFORE (STATEMENT => 'abc')");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
}

#[test]
fn create_table_typed_ast_fields() {
  // Schema, modifiers, constraints, inline index, and properties
  let pool = OreqlStringPool::new(
    "CREATE SHARED FOREIGN TABLE IF NOT EXISTS my_table (id INT NOT NULL, name VARCHAR(50), PRIMARY KEY (id), INDEX idx_name (name)) ENGINE = InnoDB COMMENT 'test'",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  assert!(statement.persistence().is_some());
  assert!(statement.scope().is_some());
  assert!(statement.if_not_exists().is_some());
  assert!(statement.table().is_some());
  assert_eq!(statement.columns().count(), 2);
  assert_eq!(statement.constraints().count(), 1);
  assert_eq!(statement.indexes().count(), 1);
  assert_eq!(statement.properties().count(), 2);
  assert!(statement.table_of().is_none());
  assert!(statement.partition_of().is_none());

  // Typed table `OF type_name (...)` keeps columns and constraints flat on `CreateTableStatement`
  let pool =
    OreqlStringPool::new("CREATE TABLE my_db.emp OF my_schema.emp_type (id INT, PRIMARY KEY (id))");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.table().unwrap().parts().count(),
    2
  );
  let table_of = statement.table_of().unwrap();
  assert_eq!(
    table_of.type_name().unwrap().parts().count(),
    2
  );
  let column = statement.columns().next().unwrap();
  assert_eq!(
    column.data_type().unwrap().parts().count(),
    1
  );
  assert_eq!(statement.columns().count(), 1);
  assert_eq!(statement.constraints().count(), 1);

  // Partitioned table `PARTITION OF parent (...) FOR VALUES FROM (1) TO (10)`
  let pool = OreqlStringPool::new(
    "CREATE TABLE sales_2025 PARTITION OF sales (id INT, CHECK (id > 0)) FOR VALUES FROM (1) TO (10)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let partition_of = statement.partition_of().unwrap();
  assert!(partition_of.parent().is_some());
  assert_eq!(statement.columns().count(), 1);
  assert_eq!(statement.constraints().count(), 1);
  assert_eq!(statement.properties().count(), 1);

  // Default partition `PARTITION OF parent DEFAULT`
  let pool = OreqlStringPool::new("CREATE TABLE sales_default PARTITION OF sales DEFAULT");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let partition_of = statement.partition_of().unwrap();
  assert!(partition_of.parent().is_some());
  assert_eq!(statement.properties().count(), 1);

  // `DEEP CLONE` and `SHALLOW CLONE`
  let pool = OreqlStringPool::new("CREATE TABLE t DEEP CLONE src");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let table_copy = statement.table_copy().unwrap();
  assert!(table_copy.table().is_some());

  let pool = OreqlStringPool::new("CREATE TABLE t SHALLOW CLONE src");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let table_copy = statement.table_copy().unwrap();
  assert!(table_copy.table().is_some());

  // CTAS `AS SELECT ...`
  struct StubQueryDialect;
  impl DialectParser for StubQueryDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectParserConfig<StubQueryDialect>> =
        std::sync::LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
    fn parse_select(context: &mut ParserContext<'_>) {
      context.builder.start_node();
      context.eat_next_significant_token::<Self>(); // SELECT
      context.eat_next_significant_token::<Self>(); // 1
      context
        .builder
        .finish_node(OreqlSyntaxKind::SelectStatement);
    }
  }
  let pool = OreqlStringPool::new("CREATE TABLE t AS SELECT 1");
  let mut ctx = ParserContext::new(&pool);
  StubQueryDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  assert!(statement.as_query().is_some());

  // Typed property & constraint accessors for post-validation
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT OPTIONS (desc = 'id'), EXCLUDE USING gist (id)) DEFAULT CHARACTER SET = utf8mb4 USING heap",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let column = statement.columns().next().unwrap();
  assert_eq!(column.constraints().count(), 1);
  let exclude = statement
    .constraints()
    .find_map(|constraint| ExcludeConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(exclude.method().is_some());
  let properties: Vec<TablePropertyGroup> = statement.properties().collect();
  assert_eq!(properties.len(), 2);
  let charset = CharacterSetProperty::cast(properties[0].syntax()).unwrap();
  assert!(charset.name().is_some());
  let using = UsingProperty::cast(properties[1].syntax()).unwrap();
  assert!(using.name().is_some());

  let pool = OreqlStringPool::new("CREATE TABLE p PARTITION OF parent DEFAULT");
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let bound = statement
    .properties()
    .find_map(|property| PartitionBoundProperty::cast(property.syntax()))
    .unwrap();
  assert!(bound.kind().is_some());

  // Named constraints expose `constraint_name()` directly on the concrete constraint node
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (id INT CONSTRAINT nn_id NOT NULL, CONSTRAINT pk_t PRIMARY KEY (id), UNIQUE uq_id (id))",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let column = statement.columns().next().unwrap();
  let not_null = column
    .constraints()
    .find_map(|constraint| NotNullConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(not_null.constraint_name().unwrap().name().is_some());

  let primary_key = statement
    .constraints()
    .find_map(|constraint| PrimaryKeyConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(primary_key.constraint_name().unwrap().name().is_some());
  assert_eq!(primary_key.columns().count(), 1);

  let unique = statement
    .constraints()
    .find_map(|constraint| UniqueConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(unique.constraint_name().unwrap().name().is_some());
  assert_eq!(unique.columns().count(), 1);

  // `ReferencesConstraint` distinguishes `on_delete` and `on_update` actions and columns
  let pool = OreqlStringPool::new(
    "CREATE TABLE t (a INT REFERENCES parent(id) ON DELETE CASCADE ON UPDATE RESTRICT)",
  );
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());
  let tree = ctx.builder.finish();
  let statement = CreateTableStatement::cast(tree.root()).unwrap();
  let column = statement.columns().next().unwrap();
  let references = column
    .constraints()
    .find_map(|constraint| ReferencesConstraint::cast(constraint.syntax()))
    .unwrap();
  assert!(references.table().is_some());
  assert_eq!(references.columns().count(), 1);
  assert!(references.on_delete().unwrap().action().is_some());
  assert!(references.on_update().unwrap().action().is_some());
}

#[test]
fn create_table_handler_feature_flags_tune_dialect_behavior() {
  struct MinimalKeyDialect;
  impl DialectParser for MinimalKeyDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static CONFIG: std::sync::LazyLock<DialectTokenizerConfig<MinimalKeyDialect>> =
        std::sync::LazyLock::new(DialectTokenizerConfig::default);
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: std::sync::OnceLock<DialectParserConfig<MinimalKeyDialect>> =
        std::sync::OnceLock::new();
      CONFIG.get_or_init(|| {
        let mut config = DialectParserConfig::<Self>::default();
        config.table_constraints = SyntaxDispatchTable::from_entries(&[(
          &[OreqlSyntaxKind::KeywordPrimaryKey],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_primary_key_constraint::<Self>(&KeyConstraintConfig {
              constraint_modifiers: None,
              features: KeyConstraintFeatures::NONE,
            })
          }),
        )]);
        config
      })
    }
  }

  // Plain `PRIMARY KEY (id)` succeeds
  let pool = OreqlStringPool::new("CREATE TABLE t (id INT, PRIMARY KEY (id))");
  let mut ctx = ParserContext::new(&pool);
  MinimalKeyDialect::parse_statement(&mut ctx);
  assert!(ctx.diagnostics.is_empty());

  // `PRIMARY KEY (id) INCLUDE (name)` emits UnexpectedToken when INCLUDE_COLUMNS is disabled
  let pool = OreqlStringPool::new("CREATE TABLE t (id INT, PRIMARY KEY (id) INCLUDE (name))");
  let mut ctx = ParserContext::new(&pool);
  MinimalKeyDialect::parse_statement(&mut ctx);
  assert_eq!(
    ctx.diagnostics.iter().map(|d| &d.kind).collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::UnexpectedToken]
  );
}
