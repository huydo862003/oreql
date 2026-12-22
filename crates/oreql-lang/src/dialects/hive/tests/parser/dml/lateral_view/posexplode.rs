use super::*;

#[test]
fn hive__select__lateral_view_posexplode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, pos, tag FROM t LATERAL VIEW posexplode(tags) tmp AS pos, tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "pos")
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
      (Identifier "posexplode")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "pos")
    (Comma ",")
    (Whitespace " ")
    (Identifier "tag")))"#
  );
}
