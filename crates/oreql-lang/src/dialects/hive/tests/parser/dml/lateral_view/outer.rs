use super::*;

#[test]
fn hive__select__lateral_view_outer__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t LATERAL VIEW OUTER explode(tags) tmp AS tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (Whitespace " ")
    (KeywordOuter "OUTER")
    (CallExpression
      (Whitespace " ")
      (Identifier "explode")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "tag")))"#
  );
}
