use super::*;

/// LISTAGG - Oracle string aggregation
#[test]
fn oracle__functions__listagg__should_parse() {
  assert_expression!(
    OracleDialect,
    "LISTAGG(name, ', ')",
    r#"(CallExpression
  (Identifier "LISTAGG")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "', '"))
  (RParen ")"))"#
  );
}

/// LISTAGG with WITHIN GROUP (ORDER BY ...)
#[test]
fn oracle__functions__listagg_within_group__should_parse() {
  assert_expression!(
    OracleDialect,
    "LISTAGG(name, ', ') WITHIN GROUP (ORDER BY name)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "LISTAGG")
    (LParen "(")
    (Identifier "name")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "', '"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")))
  (RParen ")"))"#
  );
}
