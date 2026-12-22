
#[test]
fn sqlite__group_concat__should_parse() {
  assert_expression!(SqliteDialect, "GROUP_CONCAT(col)", r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#);
}

#[test]
fn sqlite__group_concat_sep__should_parse() {
  assert_expression!(SqliteDialect, "GROUP_CONCAT(col, ',')", r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#);
}

#[test]
fn sqlite__stddev__should_parse() {
  assert_expression!(
    SqliteDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__variance__should_parse() {
  assert_expression!(
    SqliteDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__md5__should_parse() {
  assert_expression!(
    SqliteDialect,
    "MD5('hello')",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__position__should_parse() {
  assert_expression!(
    SqliteDialect,
    "POSITION('hello' IN col)",
    r#"(CallExpression
  (KeywordPosition "POSITION")
  (LParen "(")
  (PositionArgumentSpecialForm
    (StringLiteral
      (String "'hello'"))
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__bit_and__should_parse() {
  assert_expression!(
    SqliteDialect,
    "BIT_AND(flags)",
    r#"(CallExpression
  (Identifier "BIT_AND")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__bit_or__should_parse() {
  assert_expression!(
    SqliteDialect,
    "BIT_OR(flags)",
    r#"(CallExpression
  (Identifier "BIT_OR")
  (LParen "(")
  (Identifier "flags")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__trim_both__should_parse() {
  assert_expression!(
    SqliteDialect,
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
    (KeywordText "str"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__trim_leading__should_parse() {
  assert_expression!(
    SqliteDialect,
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
    (KeywordText "str"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__trim_trailing__should_parse() {
  assert_expression!(
    SqliteDialect,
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
    (KeywordText "str"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__substring_from_for__should_parse() {
  assert_expression!(
    SqliteDialect,
    "SUBSTRING(str FROM 1 FOR 5)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (KeywordText "str")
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
fn sqlite__overlay__should_parse() {
  assert_expression!(
    SqliteDialect,
    "OVERLAY(str PLACING 'x' FROM 2 FOR 3)",
    r#"(CallExpression
  (KeywordOverlay "OVERLAY")
  (LParen "(")
  (OverlayArgumentSpecialForm
    (KeywordText "str")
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
      (Number "3")))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__timestampadd__should_parse() {
  assert_expression!(
    SqliteDialect,
    "TIMESTAMPADD(MONTH, 1, NOW())",
    r#"(CallExpression
  (Identifier "TIMESTAMPADD")
  (LParen "(")
  (Identifier "MONTH")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "NOW")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__timestampdiff__should_parse() {
  assert_expression!(
    SqliteDialect,
    "TIMESTAMPDIFF(DAY, start_date, end_date)",
    r#"(CallExpression
  (Identifier "TIMESTAMPDIFF")
  (LParen "(")
  (Identifier "DAY")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_date")
  (Comma ",")
  (Whitespace " ")
  (Identifier "end_date")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__str_to_date__should_parse() {
  assert_expression!(
    SqliteDialect,
    "STR_TO_DATE('2024-01-01', '%Y-%m-%d')",
    r#"(CallExpression
  (Identifier "STR_TO_DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'%Y-%m-%d'"))
  (RParen ")"))"#
  );
}
