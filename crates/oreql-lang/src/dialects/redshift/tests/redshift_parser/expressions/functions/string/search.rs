use super::*;

#[test]
fn redshift__charindex__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CHARINDEX('a', col)",
    r#"(CallExpression
  (Identifier "CHARINDEX")
  (LParen "(")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__charindex_with_start__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CHARINDEX('x', col, 3)",
    r#"(CallExpression
  (Identifier "CHARINDEX")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__position__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "POSITION('a' IN col)",
    r#"(CallExpression
  (KeywordPosition "POSITION")
  (LParen "(")
  (PositionArgumentSpecialForm
    (StringLiteral
      (String "'a'"))
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__strpos__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "STRPOS(col, 'sub')",
    r#"(CallExpression
  (Identifier "STRPOS")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'sub'"))
  (RParen ")"))"#
  );
}
