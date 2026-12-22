use super::*;

#[test]
fn oracle__unary__negation__should_parse() {
  assert_expression!(
    OracleDialect,
    "-1",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (NumberLiteral
    (Number "1")))"#
  );
}

#[test]
fn oracle__unary__not__should_parse() {
  assert_expression!(
    OracleDialect,
    "NOT x",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "x"))"#
  );
}

#[test]
fn oracle__expression__connect_by_root__should_parse() {
  assert_expression!(
    OracleDialect,
    "CONNECT_BY_ROOT name",
    r#"(UnaryExpression
  (Operator
    (KeywordConnectByRoot "CONNECT_BY_ROOT"))
  (Whitespace " ")
  (Identifier "name"))"#
  );
}

#[test]
fn oracle__expression__prior__should_parse() {
  assert_expression!(
    OracleDialect,
    "PRIOR id",
    r#"(UnaryExpression
  (Operator
    (KeywordPrior "PRIOR"))
  (Whitespace " ")
  (Identifier "id"))"#
  );
}

#[test]
fn oracle__expression__outer_join_plus__should_parse() {
  assert_expression!(
    OracleDialect,
    "t1.id(+)",
    r#"(UnaryExpression
  (DotExpression
    (Identifier "t1")
    (Dot ".")
    (Identifier "id"))
  (OuterJoinPlus "(+)"))"#
  );
}

#[test]
fn oracle__unary_plus__should_parse() {
  assert_expression!(
    OracleDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn oracle__or_and_precedence__should_parse() {
  assert_expression!(
    OracleDialect,
    "a OR b AND c",
    r#"(BinaryExpression
  (KeywordA "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (KeywordAnd "AND"))
    (Whitespace " ")
    (Identifier "c")))"#
  );
}
