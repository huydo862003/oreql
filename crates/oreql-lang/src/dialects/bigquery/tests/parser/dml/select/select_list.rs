use super::*;

/// BigQuery SELECT AS STRUCT col1, col2 FROM t
#[test]
fn bigquery__select__as_struct__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT AS STRUCT 1, 'x'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordStruct "STRUCT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'x'")))))"#
  );
}

/// BigQuery SELECT AS VALUE col FROM t
#[test]
fn bigquery__select__as_value__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT AS VALUE col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordValue "VALUE")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// BigQuery SELECT expr.* qualified wildcard expands struct fields
#[test]
fn bigquery__select__qualified_wildcard__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT t.* FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
