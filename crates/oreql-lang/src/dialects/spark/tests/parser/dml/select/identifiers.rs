use super::*;

/// Spark SELECT with backtick-quoted column name (backticks included in Identifier token)
#[test]
fn spark__select__backtick_column__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT `col` FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "`col`")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Spark backtick regex column names (backtick identifier)
#[test]
fn spark__select__backtick_regex_column__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT `col.*` FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "`col.*`")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
