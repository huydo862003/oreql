use super::*;

#[test]
fn redshift__coalesce__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COALESCE(a, b, 0)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__nvl__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NVL(col, 0)",
    r#"(CallExpression
  (Identifier "NVL")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__decode__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "DECODE(col, 1, 'one', 'other')",
    r#"(CallExpression
  (Identifier "DECODE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'one'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'other'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__greatest__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__least__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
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

#[test]
fn redshift__nullif__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__nvl2__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NVL2(col, 'not null', 'null')",
    r#"(CallExpression
  (Identifier "NVL2")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'not null'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'null'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__zeroifnull__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ZEROIFNULL(col)",
    r#"(CallExpression
  (Identifier "ZEROIFNULL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__ifnull__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IFNULL(col, 0)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__iff__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IFF(col > 0, 'positive', 'non-positive')",
    r#"(CallExpression
  (Identifier "IFF")
  (LParen "(")
  (BinaryExpression
    (Identifier "col")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'positive'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'non-positive'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__nullifzero__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "NULLIFZERO(col)",
    r#"(CallExpression
  (Identifier "NULLIFZERO")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__emptyasnull__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EMPTYASNULL(col)",
    r#"(CallExpression
  (Identifier "EMPTYASNULL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__booleanifzero__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BOOLAND_AGG(col)",
    r#"(CallExpression
  (Identifier "BOOLAND_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
