use super::*;

/// Hive LIMIT offset, count comma-syntax
#[test]
fn hive__select__limit_offset_comma__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT * FROM t LIMIT 10, 20",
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
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "20"))))"#
  );
}
