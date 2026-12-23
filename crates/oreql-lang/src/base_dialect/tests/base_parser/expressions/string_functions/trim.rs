use super::*;

/// TRIM function
#[test]
fn base__string_functions__trim_expression__should_parse() {
  assert_expression!(
    "TRIM(BOTH ' ' FROM s)",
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
    (Identifier "s"))
  (RParen ")"))"#
  );
}

/// TRIM with LEADING qualifier
#[test]
fn base__string_functions__trim_leading__should_parse() {
  assert_expression!(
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

/// TRIM with TRAILING qualifier
#[test]
fn base__string_functions__trim_trailing__should_parse() {
  assert_expression!(
    "TRIM(TRAILING ' ' FROM s)",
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
    (Identifier "s"))
  (RParen ")"))"#
  );
}

/// TRIM with no trim char (just trim whitespace from both sides) - ISO SQL E021-09
#[test]
fn base__string_functions__trim_no_char__should_parse() {
  assert_expression!(
    "TRIM(s)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (Identifier "s"))
  (RParen ")"))"#
  );
}

/// LTRIM - SQL:2023 left trim
#[test]
fn base__string_functions__ltrim__should_parse() {
  assert_expression!(
    "LTRIM(s)",
    r#"(CallExpression
  (Identifier "LTRIM")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// RTRIM - SQL:2023 right trim
#[test]
fn base__string_functions__rtrim__should_parse() {
  assert_expression!(
    "RTRIM(s)",
    r#"(CallExpression
  (Identifier "RTRIM")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// BTRIM - SQL:2023 T056 both-ends trim
#[test]
fn base__string_functions__btrim__should_parse() {
  assert_expression!(
    "BTRIM(s)",
    r#"(CallExpression
  (Identifier "BTRIM")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// BTRIM with trim char - SQL:2023 T056
#[test]
fn base__string_functions__btrim_with_char__should_parse() {
  assert_expression!(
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
