use super::*;
use crate::OreqlDiagnosticKind;

/// Unrecognized prefix modifier between CREATE and TABLE wraps in ErrorNode, table still parses
#[test]
fn base__create_table__unrecognized_prefix_modifier_recovers__should_parse() {
  assert_tree!(
    "CREATE UNKNOWN TABLE t (a INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (ErrorNode
    (Whitespace " ")
    (KeywordUnknown "UNKNOWN"))
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedKeyword { expected: "TABLE" }]
  );
}

/// Unexpected tokens in column definition body wrap in ErrorNode, subsequent columns still parse
#[test]
fn base__create_table__schema_recovers_from_unexpected_tokens__should_parse() {
  assert_tree!(
    "CREATE TABLE t (id INT ???, name TEXT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// Unexpected tokens inside column list (e.g. inside PRIMARY KEY columns) wrap in ErrorNode
#[test]
fn base__create_table__column_list_recovers_from_unexpected_tokens__should_parse() {
  assert_tree!(
    "CREATE TABLE t (PRIMARY KEY (a ???, b))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (PrimaryKeyConstraint
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "a"))
    (ErrorNode
      (Whitespace " ")
      (DQuestion "??")
      (Question "?"))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")"))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// Trailing garbage after the closing paren wraps in ErrorNode
#[test]
fn base__create_table__trailing_garbage_wrapped_in_error_node__should_parse() {
  assert_tree!(
    "CREATE TABLE t (id INT) GARBAGE ???",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
    (Question "?")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// Completely unknown object kind after CREATE wraps the whole statement in ErrorNode
#[test]
fn base__create__unknown_object_wrapped_in_error_node__should_parse() {
  assert_tree!(
    "CREATE UNKNOWN_THING foo",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (Identifier "UNKNOWN_THING")
  (Whitespace " ")
  (Identifier "foo"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}

/// Non-CTA CREATE TABLE with no data types on columns requires types (emits diagnostics)
#[test]
fn base__create_table__non_cta_requires_column_types__should_parse() {
  assert_tree!(
    "CREATE TABLE t (a, b)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
