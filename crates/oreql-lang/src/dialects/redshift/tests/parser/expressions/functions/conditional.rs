use super::*;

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

/// Redshift CONVERT function (type conversion)
#[test]
fn redshift__expr__convert__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT CONVERT(INT, col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "CONVERT")
        (LParen "(")
        (KeywordInt "INT")
        (Comma ",")
        (Whitespace " ")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
