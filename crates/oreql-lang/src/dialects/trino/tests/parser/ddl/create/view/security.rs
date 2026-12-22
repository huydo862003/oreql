use super::*;

/// Trino CREATE VIEW v SECURITY DEFINER|INVOKER AS SELECT
#[test]
fn trino__create_view__security__should_parse() {
  // SECURITY DEFINER
  assert_tree!(
    TrinoDialect,
    "CREATE VIEW v SECURITY DEFINER AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (KeywordDefiner "DEFINER")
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
  // SECURITY INVOKER
  assert_tree!(
    TrinoDialect,
    "CREATE OR REPLACE VIEW v SECURITY INVOKER AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (KeywordInvoker "INVOKER")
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
