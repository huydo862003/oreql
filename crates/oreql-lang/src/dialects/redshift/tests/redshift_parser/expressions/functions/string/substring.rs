use super::*;

#[test]
fn redshift__substring__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUBSTRING(col, 1, 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "col")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__substring_from_for__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUBSTRING(col FROM 1 FOR 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordFor "FOR")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__substring_2arg__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUBSTRING(col, 3)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "col")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "3")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__left__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LEFT(col, 5)",
    r#"(CallExpression
  (KeywordLeft "LEFT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__right__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "RIGHT(col, 5)",
    r#"(CallExpression
  (KeywordRight "RIGHT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__split_part__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SPLIT_PART(col, ',', 1)",
    r#"(CallExpression
  (Identifier "SPLIT_PART")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
