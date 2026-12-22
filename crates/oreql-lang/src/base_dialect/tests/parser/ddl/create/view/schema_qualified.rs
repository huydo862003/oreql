use super::*;

#[test]
fn base__create_view__with_schema_qualified_name__should_parse() {
  assert_tree!(
    "CREATE VIEW myschema.v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "v"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn base__create_view__schema_qualified_select__should_parse() {
  assert_tree!(
    "CREATE VIEW analytics.v_revenue AS SELECT year, SUM(total) FROM sales GROUP BY year",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "analytics")
    (Dot ".")
    (Identifier "v_revenue"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "year")
        (Comma ",")
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "total")
          (RParen ")"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "sales")))
    (GroupByClause
      (Whitespace " ")
      (KeywordGroupBy "GROUP BY")
      (Whitespace " ")
      (Identifier "year"))))"#
  );
}
