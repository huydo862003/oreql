use super::*;

/// CREATE VIEW IF NOT EXISTS skips creation when the view already exists
#[test]
fn sqlite__create_view_statement__with_if_not_exists_guard__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIEW IF NOT EXISTS v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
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
