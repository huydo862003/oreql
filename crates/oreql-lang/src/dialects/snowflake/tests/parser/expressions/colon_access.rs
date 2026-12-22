use super::*;

/// Snowflake semi-structured colon access: `col:field`
#[test]
fn snowflake__expr__colon_access__simple__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "col:field",
    r#"(DotExpression
  (Identifier "col")
  (Colon ":")
  (Identifier "field"))"#
  );
}

/// Snowflake semi-structured colon access with subsequent cast: `col:field::INT`
#[test]
fn snowflake__expr__colon_access__with_cast__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "col:field::INT",
    r#"(TypeCastExpression
  (DotExpression
    (Identifier "col")
    (Colon ":")
    (Identifier "field"))
  (DColon "::")
  (DataType
    (KeywordInt "INT")))"#
  );
}

/// Snowflake semi-structured colon access in SELECT: `SELECT col:field FROM t`
///
/// Snowflake colon access `col:field` in a SELECT list
#[test]
fn snowflake__select__colon_access__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "SELECT col:field FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "col")
        (Colon ":")
        (Identifier "field"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Snowflake JSON extraction to text: `doc ->> 'key'`
#[test]
fn snowflake__expr__json_access_text__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "doc ->> 'key'",
    r#"(JsonAccessTextExpression
  (Identifier "doc")
  (Whitespace " ")
  (DArrow "->>")
  (StringLiteral
    (Whitespace " ")
    (String "'key'")))"#
  );
}
