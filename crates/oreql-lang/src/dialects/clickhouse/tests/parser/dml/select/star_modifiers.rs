use super::*;

/// ClickHouse SELECT * EXCEPT (cols): exclude specific columns from star expansion
#[test]
fn clickhouse__select__star_except__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * EXCEPT (id, name) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExcept "EXCEPT")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (Comma ",")
          (Whitespace " ")
          (Identifier "name")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse SELECT * REPLACE (expr AS col): redefine a column value within star expansion
#[test]
fn clickhouse__select__star_replace__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * REPLACE (amount * 100 AS amount) FROM t",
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
            (Identifier "amount")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "100")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "amount"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
