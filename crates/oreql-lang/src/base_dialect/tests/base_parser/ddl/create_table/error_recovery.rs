use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{OreqlDiagnosticKind, OreqlStringPool};

#[test]
fn create_table_unrecognized_prefix_modifier_recovers_to_table() {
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
