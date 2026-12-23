use super::*;

#[test]
fn tsql__dateadd__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATEADD(day, 7, GETDATE())",
    r#"(CallExpression
  (Identifier "DATEADD")
  (LParen "(")
  (Identifier "day")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "7"))
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__datediff__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATEDIFF(day, start_dt, end_dt)",
    r#"(CallExpression
  (Identifier "DATEDIFF")
  (LParen "(")
  (Identifier "day")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_dt")
  (Comma ",")
  (Whitespace " ")
  (Identifier "end_dt")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__extract__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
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
fn tsql__timestampadd__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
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
fn tsql__timestampdiff__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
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
fn tsql__str_to_date__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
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
