use super::*;

#[test]
fn redshift__regexp_replace__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGEXP_REPLACE(col, '[0-9]', 'X')",
    r#"(CallExpression
  (Identifier "REGEXP_REPLACE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'[0-9]'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'X'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regexp_replace_with_flags__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGEXP_REPLACE(col, 'a+', 'b', 1, 0, 'i')",
    r#"(CallExpression
  (Identifier "REGEXP_REPLACE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a+'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'i'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regexp_substr__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGEXP_SUBSTR(col, '[0-9]+')",
    r#"(CallExpression
  (Identifier "REGEXP_SUBSTR")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'[0-9]+'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regexp_count__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGEXP_COUNT(col, '[0-9]')",
    r#"(CallExpression
  (Identifier "REGEXP_COUNT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'[0-9]'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regexp_instr__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGEXP_INSTR(col, '[0-9]+')",
    r#"(CallExpression
  (Identifier "REGEXP_INSTR")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'[0-9]+'"))
  (RParen ")"))"#
  );
}
