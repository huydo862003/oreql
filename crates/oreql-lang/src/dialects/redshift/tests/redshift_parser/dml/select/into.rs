use super::*;

#[test]
fn redshift__select__into__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a, b INTO temp_table FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableExpression
      (Whitespace " ")
      (Identifier "temp_table")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select_into__temp__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a INTO TEMP TABLE temp_t FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordTemp "TEMP")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (TableExpression
      (Whitespace " ")
      (Identifier "temp_t")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
