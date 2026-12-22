use super::*;

/// Snowflake EQUAL_NULL(a, b): NULL-safe equality function
#[test]
fn snowflake__select__equal_null__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT EQUAL_NULL(a, b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "EQUAL_NULL")
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Snowflake GET_PATH(obj, 'key'): semi-structured path extraction
#[test]
fn snowflake__select__get_path__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT GET_PATH(obj, 'key') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "GET_PATH")
        (LParen "(")
        (Identifier "obj")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'key'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
