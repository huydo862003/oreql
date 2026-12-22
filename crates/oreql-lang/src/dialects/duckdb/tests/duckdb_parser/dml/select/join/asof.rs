use super::*;

#[test]
fn duckdb__select__join__asof__on__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t ASOF JOIN other ON t.ts >= other.ts",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordAsof "ASOF")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "other"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "ts"))
          (Operator
            (Whitespace " ")
            (Gte ">="))
          (DotExpression
            (Whitespace " ")
            (Identifier "other")
            (Dot ".")
            (Identifier "ts")))))))"#
  );
}

#[test]
fn duckdb__select__join__asof__using__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t ASOF JOIN other USING (ts)",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordAsof "ASOF")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "other"))
      (JoinUsingClause
        (Whitespace " ")
        (KeywordUsing "USING")
        (Whitespace " ")
        (LParen "(")
        (Identifier "ts")
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__join__left_asof__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t LEFT ASOF JOIN other ON t.ts >= other.ts",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordAsof "ASOF")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "other"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "ts"))
          (Operator
            (Whitespace " ")
            (Gte ">="))
          (DotExpression
            (Whitespace " ")
            (Identifier "other")
            (Dot ".")
            (Identifier "ts")))))))"#
  );
}
