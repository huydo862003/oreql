use super::*;

#[test]
fn redshift__date_trunc__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DATE_TRUNC('month', dt)",
    r#"(CallExpression
  (Identifier "DATE_TRUNC")
  (LParen "(")
  (StringLiteral
    (String "'month'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__convert_timezone__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONVERT_TIMEZONE('UTC', 'PST', dt)",
    r#"(CallExpression
  (Identifier "CONVERT_TIMEZONE")
  (LParen "(")
  (StringLiteral
    (String "'UTC'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'PST'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_date__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_DATE('2024-01-01', 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_timestamp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_TIMESTAMP('2024-01-01', 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_TIMESTAMP")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__datepart__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DATEPART(month, created_at)",
    r#"(CallExpression
  (Identifier "DATEPART")
  (LParen "(")
  (Identifier "month")
  (Comma ",")
  (Whitespace " ")
  (Identifier "created_at")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_char__with_format__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_CHAR(col, 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_CHAR")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_number__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_NUMBER(col, '9999.99')",
    r#"(CallExpression
  (Identifier "TO_NUMBER")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'9999.99'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trunc_date__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRUNC(GETDATE())",
    r#"(CallExpression
  (Identifier "TRUNC")
  (LParen "(")
  (CallExpression
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__convert__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONVERT(VARCHAR, col)",
    r#"(CallExpression
  (Identifier "CONVERT")
  (LParen "(")
  (KeywordVarchar "VARCHAR")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trunc_with_format__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRUNC(dt, 'MM')",
    r#"(CallExpression
  (Identifier "TRUNC")
  (LParen "(")
  (Identifier "dt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'MM'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__date_part__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DATE_PART(year, dt)",
    r#"(CallExpression
  (Identifier "DATE_PART")
  (LParen "(")
  (Identifier "year")
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__timezone__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TIMEZONE('UTC', dt)",
    r#"(CallExpression
  (Identifier "TIMEZONE")
  (LParen "(")
  (StringLiteral
    (String "'UTC'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}
