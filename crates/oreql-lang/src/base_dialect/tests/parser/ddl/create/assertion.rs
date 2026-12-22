use super::*;

/// CREATE ASSERTION name CHECK (condition) - ISO SQL
#[test]
fn base__create_assertion__basic__should_parse() {
  assert_tree!(
    "CREATE ASSERTION my_assert CHECK (x > 0)",
    r#"(CreateAssertionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAssertion "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")")))"#
  );
}

/// CREATE ASSERTION with DEFERRABLE - ISO SQL
#[test]
fn base__create_assertion__deferrable__should_parse() {
  assert_tree!(
    "CREATE ASSERTION my_assert CHECK (1 = 1) DEFERRABLE",
    r#"(CreateAssertionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAssertion "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (NumberLiteral
        (Number "1"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (RParen ")"))
  (DeferrabilityClause
    (Whitespace " ")
    (KeywordDeferrable "DEFERRABLE")))"#
  );
}

/// CREATE ASSERTION with NOT DEFERRABLE - ISO SQL
#[test]
fn base__create_assertion__not_deferrable__should_parse() {
  assert_tree!(
    "CREATE ASSERTION my_assert CHECK (1 = 1) NOT DEFERRABLE",
    r#"(CreateAssertionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAssertion "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (NumberLiteral
        (Number "1"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (RParen ")"))
  (DeferrabilityClause
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordDeferrable "DEFERRABLE")))"#
  );
}

/// DROP ASSERTION - ISO SQL
#[test]
fn base__drop_assertion__basic__should_parse() {
  assert_tree!(
    "DROP ASSERTION my_assert",
    r#"(DropAssertionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordAssertion "ASSERTION")
  (Whitespace " ")
  (Identifier "my_assert"))"#
  );
}
