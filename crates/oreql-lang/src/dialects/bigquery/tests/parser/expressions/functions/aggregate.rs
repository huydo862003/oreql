use super::*;

/// BigQuery COUNT(DISTINCT col): distinct aggregate
#[test]
fn bigquery__expr__functions__count_distinct__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// BigQuery SUM(DISTINCT amount): distinct sum
#[test]
fn bigquery__expr__functions__sum_distinct__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SUM(DISTINCT amount)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "amount")
  (RParen ")"))"#
  );
}

/// BigQuery COUNT(col HAVING MAX val): aggregate with HAVING MAX filter
#[test]
fn bigquery__expr__count_having_max__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT COUNT(col HAVING MAX val) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (Identifier "col")
        (HavingClause
          (Whitespace " ")
          (KeywordHaving "HAVING")
          (Whitespace " ")
          (Identifier "MAX")
          (Whitespace " ")
          (Identifier "val"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
