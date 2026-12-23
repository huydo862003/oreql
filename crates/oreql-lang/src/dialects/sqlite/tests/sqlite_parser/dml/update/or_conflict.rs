use super::*;

/// UPDATE OR REPLACE conflict resolution
#[test]
fn sqlite__update__or_replace__should_parse() {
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
    (Whitespace " ")
    (Identifier "t"))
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
fn sqlite__update__or_ignore__should_parse() {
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
    (Whitespace " ")
    (Identifier "t"))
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
fn sqlite__update__or_abort__should_parse() {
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
    (Whitespace " ")
    (Identifier "t"))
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
fn sqlite__update__or_rollback__should_parse() {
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
    (Whitespace " ")
    (Identifier "t"))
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
fn sqlite__update__or_fail__should_parse() {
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
    (Whitespace " ")
    (Identifier "t"))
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
