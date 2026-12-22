use super::*;

/// Snowflake LATERAL FLATTEN(INPUT => col) table function for array expansion
#[test]
fn snowflake__select__lateral_flatten__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT f.value FROM t, LATERAL FLATTEN(INPUT => t.arr) f",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "f")
        (Dot ".")
        (Identifier "value"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (CallExpression
            (Whitespace " ")
            (Identifier "FLATTEN")
            (LParen "(")
            (LambdaExpression
              (Identifier "INPUT")
              (Whitespace " ")
              (FatArrow "=>")
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "arr")))
            (RParen ")")))
        (Whitespace " ")
        (Identifier "f")))))"#
  );
}

/// FLATTEN with named args (input =>, outer =>, etc.)
#[test]
fn snowflake__select__flatten_named_args__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT * FROM FLATTEN(input => t.arr)",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "FLATTEN")
        (LParen "(")
        (LambdaExpression
          (Identifier "input")
          (Whitespace " ")
          (FatArrow "=>")
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "arr")))
        (RParen ")")))))"#
  );
}
