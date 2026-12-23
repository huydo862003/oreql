use super::*;

#[test]
fn redshift__schema_qualified_column__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "schema.table.col",
    r#"(DotExpression
  (DotExpression
    (KeywordSchema "schema")
    (Dot ".")
    (KeywordTable "table"))
  (Dot ".")
  (Identifier "col"))"#
  );
}

#[test]
fn redshift__parenthesized__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT (a + b) * c",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (ParenExpression
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "a")
            (Operator
              (Whitespace " ")
              (Plus "+"))
            (Whitespace " ")
            (Identifier "b"))
          (RParen ")"))
        (Operator
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (Identifier "c")))))"#
  );
}

#[test]
fn redshift__row_constructor__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ROW(1, 'a', true)",
    r#"(RowExpression
  (KeywordRow "ROW")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "true"))
  (RParen ")"))"#
  );
}
