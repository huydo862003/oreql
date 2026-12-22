use super::*;

#[test]
fn hive__select__multiple_lateral_views__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, tag, kv FROM t LATERAL VIEW explode(tags) t1 AS tag LATERAL VIEW explode(kvs) t2 AS kv",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "tag")
      (Comma ",")
      (Whitespace " ")
      (Identifier "kv")))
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
    (Identifier "t1")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "tag"))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "explode")
      (LParen "(")
      (Identifier "kvs")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "t2")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "kv")))"#
  );
}
