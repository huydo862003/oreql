use super::*;

#[test]
fn redshift__concat__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONCAT(first_name, ' ', last_name)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "first_name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "last_name")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__concat_ws__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONCAT_WS(',', a, b, c)",
    r#"(CallExpression
  (Identifier "CONCAT_WS")
  (LParen "(")
  (StringLiteral
    (String "','"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__textcat__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TEXTCAT('hello', ' world')",
    r#"(CallExpression
  (Identifier "TEXTCAT")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' world'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__replace__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REPLACE(col, 'a', 'b')",
    r#"(CallExpression
  (KeywordReplace "REPLACE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__translate__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRANSLATE(col, 'abc', 'ABC')",
    r#"(CallExpression
  (Identifier "TRANSLATE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'abc'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'ABC'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__ascii__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ASCII(col)",
    r#"(CallExpression
  (Identifier "ASCII")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__chr__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CHR(65)",
    r#"(CallExpression
  (Identifier "CHR")
  (LParen "(")
  (NumberLiteral
    (Number "65"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_char__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_CHAR(dt, 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_CHAR")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__format__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FORMAT('%s %s', a, b)",
    r#"(CallExpression
  (KeywordFormat "FORMAT")
  (LParen "(")
  (StringLiteral
    (String "'%s %s'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__repeat__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REPEAT('a', 5)",
    r#"(CallExpression
  (Identifier "REPEAT")
  (LParen "(")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__reverse__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REVERSE(col)",
    r#"(CallExpression
  (Identifier "REVERSE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__space__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SPACE(5)",
    r#"(CallExpression
  (Identifier "SPACE")
  (LParen "(")
  (NumberLiteral
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__quote_ident__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "QUOTE_IDENT(col)",
    r#"(CallExpression
  (Identifier "QUOTE_IDENT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__quote_literal__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "QUOTE_LITERAL(col)",
    r#"(CallExpression
  (Identifier "QUOTE_LITERAL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__convert_type__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONVERT(VARCHAR, 42)",
    r#"(CallExpression
  (Identifier "CONVERT")
  (LParen "(")
  (KeywordVarchar "VARCHAR")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "42"))
  (RParen ")"))"#
  );
}
