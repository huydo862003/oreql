use super::*;

#[test]
fn duckdb__expr__extract__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "EXTRACT(YEAR FROM ts)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "ts"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__trim__should_parse() {
  assert_expression!(
    DuckdbDialect,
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

#[test]
fn duckdb__expr__position__should_parse() {
  assert_expression!(
    DuckdbDialect,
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

#[test]
fn duckdb__expr__substring__from_for__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "SUBSTRING(s FROM 2 FOR 3)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "s")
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

#[test]
fn duckdb__expr__overlay__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "OVERLAY(s PLACING 'x' FROM 2 FOR 1)",
    r#"(CallExpression
  (KeywordOverlay "OVERLAY")
  (LParen "(")
  (OverlayArgumentSpecialForm
    (Identifier "s")
    (Whitespace " ")
    (KeywordPlacing "PLACING")
    (StringLiteral
      (Whitespace " ")
      (String "'x'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (RParen ")"))"#
  );
}
