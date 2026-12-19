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

/// SUBSTRING function
#[test]
fn base__string_functions__substring_expression__should_parse() {
  assert_expression!(
    "SUBSTRING(s FROM 1 FOR 3)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "s")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "3")))
  (RParen ")"))"#
  );
}

/// POSITION function
#[test]
fn base__string_functions__position_expression__should_parse() {
  assert_expression!(
    "POSITION('x' IN s)",
    r#"(CallExpression
  (KeywordPosition "POSITION")
  (LParen "(")
  (PositionArgumentSpecialForm
    (StringLiteral
      (String "'x'"))
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "s"))
  (RParen ")"))"#
  );
}
