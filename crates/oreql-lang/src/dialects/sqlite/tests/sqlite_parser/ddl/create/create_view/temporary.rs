use super::*;

/// CREATE TEMP VIEW with TEMP shorthand creates a session-scoped view
#[test]
fn sqlite__create_view_statement__with_temp_modifier__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TEMP VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// CREATE TEMPORARY VIEW with full TEMPORARY keyword creates a session-scoped view
#[test]
fn sqlite__create_view_statement__with_temporary_modifier__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TEMPORARY VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
