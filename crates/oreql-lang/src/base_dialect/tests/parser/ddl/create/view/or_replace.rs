use super::*;

#[test]
fn base__create_view__with_or_replace__should_parse() {
  assert_tree!(
    "CREATE OR REPLACE VIEW v AS SELECT 1",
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

#[test]
fn base__create_view__or_replace_schema_qualified__should_parse() {
  assert_tree!(
    "CREATE OR REPLACE VIEW reports.v_sales AS SELECT id, total FROM sales",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "reports")
    (Dot ".")
    (Identifier "v_sales"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")
        (Comma ",")
        (Whitespace " ")
        (Identifier "total")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "sales")))))"#
  );
}
