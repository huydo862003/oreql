use super::*;

/// IF ... THEN ... END IF - ISO SQL PSM conditional
#[test]
fn base__psm__if_then_simple__should_parse() {
  assert_tree!(
    "IF x > 0 THEN SELECT 1; END IF",
    r#"(IfThenStatement
  (KeywordIf "IF")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordThen "THEN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordIf "IF"))"#
  );
}

/// IF ... THEN ... ELSE ... END IF - ISO SQL PSM
#[test]
fn base__psm__if_then_else__should_parse() {
  assert_tree!(
    "IF x > 0 THEN SELECT 1; ELSE SELECT 0; END IF",
    r#"(IfThenStatement
  (KeywordIf "IF")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordThen "THEN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordElse "ELSE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordIf "IF"))"#
  );
}

/// IF ... THEN ... ELSEIF ... THEN ... ELSE ... END IF - ISO SQL PSM
#[test]
fn base__psm__if_then_elseif_else__should_parse() {
  assert_tree!(
    "IF x > 10 THEN SELECT 'big'; ELSEIF x > 0 THEN SELECT 'pos'; ELSE SELECT 'neg'; END IF",
    r#"(IfThenStatement
  (KeywordIf "IF")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (Whitespace " ")
  (KeywordThen "THEN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StringLiteral
          (Whitespace " ")
          (String "'big'")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordElseif "ELSEIF")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordThen "THEN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StringLiteral
          (Whitespace " ")
          (String "'pos'")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordElse "ELSE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StringLiteral
          (Whitespace " ")
          (String "'neg'")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordIf "IF"))"#
  );
}
