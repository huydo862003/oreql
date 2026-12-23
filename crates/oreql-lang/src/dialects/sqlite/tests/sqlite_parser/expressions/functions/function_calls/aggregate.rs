use super::*;

#[test]
fn sqlite__group_concat__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "GROUP_CONCAT(col)",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__group_concat_sep__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "GROUP_CONCAT(col, ',')",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__stddev__basic__should_parse() {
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
fn sqlite__variance__basic__should_parse() {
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
fn sqlite__bit_and__basic__should_parse() {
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
fn sqlite__bit_or__basic__should_parse() {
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
