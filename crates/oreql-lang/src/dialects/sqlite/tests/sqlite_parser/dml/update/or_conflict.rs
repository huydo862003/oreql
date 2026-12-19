use super::*;

/// UPDATE OR REPLACE conflict resolution
#[test]
fn sqlite__update_or_replace() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR REPLACE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// UPDATE OR IGNORE conflict resolution
#[test]
fn sqlite__update_or_ignore() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR IGNORE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// UPDATE OR ABORT conflict resolution
#[test]
fn sqlite__update_or_abort() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR ABORT t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordAbort "ABORT")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// UPDATE OR ROLLBACK conflict resolution
#[test]
fn sqlite__update_or_rollback() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR ROLLBACK t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordRollback "ROLLBACK")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/// UPDATE OR FAIL conflict resolution
#[test]
fn sqlite__update_or_fail() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR FAIL t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordFail "FAIL")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
