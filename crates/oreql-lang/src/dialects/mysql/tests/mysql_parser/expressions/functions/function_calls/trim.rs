use super::*;

#[test]
fn mysql__trim__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(' hello ')",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (StringLiteral
      (String "' hello '")))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim_both__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(BOTH ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordBoth "BOTH")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim_leading__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(LEADING ' ' FROM str)",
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
    (Identifier "str"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__trim_trailing__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TRIM(TRAILING ' ' FROM str)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordTrailing "TRAILING")
    (StringLiteral
      (Whitespace " ")
      (String "' '"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "str"))
  (RParen ")"))"#
  );
}
