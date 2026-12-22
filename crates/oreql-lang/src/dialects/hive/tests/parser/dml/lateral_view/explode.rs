use super::*;

#[test]
fn hive__select__lateral_view_explode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, tag FROM t LATERAL VIEW explode(tags) tmp AS tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "tag")))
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
