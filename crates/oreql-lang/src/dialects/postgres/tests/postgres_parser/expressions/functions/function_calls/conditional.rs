use super::*;

/// COALESCE function
#[test]
fn postgres__function_calls__coalesce__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COALESCE(a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// NULLIF function
#[test]
fn postgres__function_calls__nullif__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// GREATEST function
#[test]
fn postgres__function_calls__greatest__should_parse() {
  assert_expression!(
    PostgresDialect,
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

/// LEAST function
#[test]
fn postgres__function_calls__least__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LEAST(a, b)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__upper__should_parse() {
  assert_expression!(
    PostgresDialect,
    "UPPER(name)",
    r#"(CallExpression
  (Identifier "UPPER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__lower__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LOWER(name)",
    r#"(CallExpression
  (Identifier "LOWER")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__length__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LENGTH(col)",
    r#"(CallExpression
  (Identifier "LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__round__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ROUND(x, 2)",
    r#"(CallExpression
  (Identifier "ROUND")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__abs__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ABS(x)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__floor__should_parse() {
  assert_expression!(
    PostgresDialect,
    "FLOOR(x)",
    r#"(CallExpression
  (Identifier "FLOOR")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__ceil__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CEIL(x)",
    r#"(CallExpression
  (Identifier "CEIL")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__power__should_parse() {
  assert_expression!(
    PostgresDialect,
    "POWER(x, 2)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__sqrt__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SQRT(x)",
    r#"(CallExpression
  (Identifier "SQRT")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__concat__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CONCAT(a, ' ', b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__concat_func__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CONCAT(a, ' ', b)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
#[test]
fn postgres__left__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__right__should_parse() {
  assert_expression!(
    PostgresDialect,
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
fn postgres__trim_both__should_parse() {
  assert_expression!(
    PostgresDialect,
    "TRIM(BOTH ' ' FROM col)",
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
    (Identifier "col"))
  (RParen ")"))"#
  );
}
#[test]
fn postgres__position__should_parse() {
  assert_expression!(
    PostgresDialect,
    "POSITION('x' IN col)",
    r#"(CallExpression
  (KeywordPosition "POSITION")
  (LParen "(")
  (PositionArgumentSpecialForm
    (StringLiteral
      (String "'x'"))
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "col"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__coalesce_null_first__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COALESCE(NULL, a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (NullLiteral
    (KeywordNull "NULL"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__lpad__should_parse() {
  assert_expression!(
    PostgresDialect,
    "LPAD(col, 10, '0')",
    r#"(CallExpression
  (Identifier "LPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__rpad__should_parse() {
  assert_expression!(
    PostgresDialect,
    "RPAD(col, 10, ' ')",
    r#"(CallExpression
  (Identifier "RPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__date_trunc__should_parse() {
  assert_expression!(
    PostgresDialect,
    "DATE_TRUNC('month', d)",
    r#"(CallExpression
  (Identifier "DATE_TRUNC")
  (LParen "(")
  (StringLiteral
    (String "'month'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "d")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__extract__should_parse() {
  assert_expression!(
    PostgresDialect,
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
