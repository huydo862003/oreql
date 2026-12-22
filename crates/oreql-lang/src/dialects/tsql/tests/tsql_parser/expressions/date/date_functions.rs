use super::*;

#[test]
fn tsql__expressions__dateadd__should_parse() {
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
fn tsql__expressions__datediff__should_parse() {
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
fn tsql__extract__should_parse() {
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
