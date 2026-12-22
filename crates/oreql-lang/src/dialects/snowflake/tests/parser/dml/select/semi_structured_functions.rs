use super::*;

/// Snowflake semi-structured functions (OBJECT_CONSTRUCT, ARRAY_CONSTRUCT, GET, etc.)
#[test]
fn snowflake__select__semi_structured_functions__should_parse() {
  // OBJECT_CONSTRUCT
  assert_tree!(
    SnowflakeDialect,
    "SELECT OBJECT_CONSTRUCT('k', 1)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "OBJECT_CONSTRUCT")
        (LParen "(")
        (StringLiteral
          (String "'k'"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (RParen ")")))))"#
  );
  // ARRAY_CONSTRUCT
  assert_tree!(
    SnowflakeDialect,
    "SELECT ARRAY_CONSTRUCT(1, 2, 3)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "ARRAY_CONSTRUCT")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "3"))
        (RParen ")")))))"#
  );
}
