use super::*;

/// BigQuery SELECT * REPLACE (expr AS col) replaces column value in wildcard expansion
#[test]
fn bigquery__select__star_replace__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * REPLACE (price * 2 AS price) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "price")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "price"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
