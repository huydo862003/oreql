use super::*;

#[test]
fn redshift__trim__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRIM(col)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__ltrim__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LTRIM(col)",
    r#"(CallExpression
  (Identifier "LTRIM")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__rtrim__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "RTRIM(col)",
    r#"(CallExpression
  (Identifier "RTRIM")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__btrim__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BTRIM(col, ' ')",
    r#"(CallExpression
  (Identifier "BTRIM")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trim_leading__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRIM(LEADING ' ' FROM col)",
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
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trim_trailing__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRIM(TRAILING ' ' FROM col)",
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
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trim_chars__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRIM(BOTH '.' FROM col)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (KeywordBoth "BOTH")
    (StringLiteral
      (Whitespace " ")
      (String "'.'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "col"))
  (RParen ")"))"#
  );
}
