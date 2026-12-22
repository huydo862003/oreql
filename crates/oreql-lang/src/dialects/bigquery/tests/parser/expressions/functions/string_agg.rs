use super::*;

/// BigQuery STRING_AGG with ORDER BY: ordered aggregate
#[test]
fn bigquery__expr__functions__string_agg_ordered__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "STRING_AGG(col, ', ' ORDER BY col)",
    r#"(CallExpression
  (Identifier "STRING_AGG")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "', '"))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")))
  (RParen ")"))"#
  );
}

/// BigQuery STRING_AGG aggregate function with separator
#[test]
fn bigquery__expr__functions__string_agg__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "STRING_AGG(col, ', ')",
    r#"(CallExpression
  (Identifier "STRING_AGG")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "', '"))
  (RParen ")"))"#
  );
}

/// BigQuery STRING_AGG(col, ',' ORDER BY col): ordered aggregate with single-char separator
#[test]
fn bigquery__expr__string_agg_comma_separator_ordered__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT STRING_AGG(col, ',' ORDER BY col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "STRING_AGG")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "','"))
        (OrderByClause
          (Whitespace " ")
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "col")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
