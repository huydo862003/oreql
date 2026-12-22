use super::*;

/// BEGIN ATOMIC...END - ISO SQL T151 compound statement with ATOMIC keyword
#[test]
fn base__psm__compound_statement_atomic__should_parse() {
  assert_tree!(
    "BEGIN ATOMIC SELECT 1; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordAtomic "ATOMIC")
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
  (KeywordEnd "END"))"#
  );
}

/// BEGIN ATOMIC with multiple statements: compound statement body
#[test]
fn base__psm__compound_statement_multi_stmt__should_parse() {
  assert_tree!(
    "BEGIN ATOMIC SET x = 1; SET y = 2; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordAtomic "ATOMIC")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (Semicolon ";")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "y")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "2")))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn base__psm__compound_other__should_parse() {
  assert_tree!(
    "BEGIN DECLARE x INT DEFAULT 0; SET x = x + 1; END",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (KeywordInt "INT")
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (Number "0"))"#
  );
}
