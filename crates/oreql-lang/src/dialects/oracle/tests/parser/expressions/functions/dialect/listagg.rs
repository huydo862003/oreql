use super::*;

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

#[test]
fn oracle__listagg__with_order_desc__should_parse() {
  assert_expression!(
    OracleDialect,
    "LISTAGG(name, ',') WITHIN GROUP (ORDER BY id DESC)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "LISTAGG")
    (LParen "(")
    (Identifier "name")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "','"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC"))))
  (RParen ")"))"#
  );
}
