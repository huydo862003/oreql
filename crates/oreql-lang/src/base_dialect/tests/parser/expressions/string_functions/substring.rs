use super::*;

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

/// SUBSTRING comma-based form
#[test]
fn base__string_functions__substring_comma_form__should_parse() {
  assert_expression!(
    "SUBSTRING(s, 2, 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "s")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

/// OVERLAY function
#[test]
fn base__string_functions__overlay_expression__should_parse() {
  assert_expression!(
    "OVERLAY(s PLACING 'XY' FROM 2 FOR 3)",
    r#"(CallExpression
  (KeywordOverlay "OVERLAY")
  (LParen "(")
  (OverlayArgumentSpecialForm
    (Identifier "s")
    (Whitespace " ")
    (KeywordPlacing "PLACING")
    (StringLiteral
      (Whitespace " ")
      (String "'XY'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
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
