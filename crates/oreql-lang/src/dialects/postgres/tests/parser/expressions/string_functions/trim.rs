use super::*;

#[test]
fn postgres__string_functions__trim_leading__should_parse() {
  assert_expression!(
    PostgresDialect,
    "TRIM(LEADING ' ' FROM s)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordLeading "LEADING")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "s"))
  (RParen ")"))"#
  );
}

/// TRIM with no trim char - ISO SQL E021-09
#[test]
fn postgres__string_functions__trim_no_char__should_parse() {
  assert_expression!(
    PostgresDialect,
    "TRIM(s)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (Identifier "s"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__string_functions__ltrim__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LTRIM(s)",
    r#"(CallExpression
  (Identifier "LTRIM")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// BTRIM with trim char - SQL:2023 T056
#[test]
fn postgres__string_functions__btrim_with_char__should_parse() {
  assert_expression!(
    PostgresDialect,
    "BTRIM(s, '0')",
    r#"(CallExpression
  (Identifier "BTRIM")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}
