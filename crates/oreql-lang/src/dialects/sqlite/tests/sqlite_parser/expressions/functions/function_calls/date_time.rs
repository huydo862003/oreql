use super::*;

/// DATE function call with no arguments
#[test]
fn sqlite__with_date__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "DATE()",
    r#"(CallExpression
  (KeywordDate "DATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* TYPEOF */

/// DATETIME function call with no arguments
#[test]
fn sqlite__with_datetime__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "DATETIME()",
    r#"(CallExpression
  (KeywordDatetime "DATETIME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__extract__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "EXTRACT(YEAR FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__timestampadd__basic__should_parse() {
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
fn sqlite__timestampdiff__basic__should_parse() {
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
fn sqlite__str_to_date__basic__should_parse() {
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
