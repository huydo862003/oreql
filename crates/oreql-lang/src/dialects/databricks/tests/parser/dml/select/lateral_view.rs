use super::*;

/// Databricks LATERAL VIEW explodes an array column into rows
#[test]
fn databricks__select__lateral_view__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT * FROM t LATERAL VIEW explode(tags) tmp AS tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "explode")
      (LParen "(")
      (KeywordTags "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "tag")))"#
  );
}
