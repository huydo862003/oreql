use super::*;

/// UPDATE with SET clause assigning a value
#[test]
fn update_set() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

/* where clause */

/// UPDATE with WHERE clause filtering rows
#[test]
fn update_with_where() {
  assert_tree!(
    SqliteDialect,
    "UPDATE t SET a = 1 WHERE b > 0",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "b"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/* conflict resolution */

/// UPDATE OR REPLACE conflict resolution
#[test]
fn update_or_replace() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR REPLACE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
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
fn update_or_ignore() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR IGNORE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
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
fn update_or_abort() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR ABORT t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (Identifier "ABORT")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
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
fn update_or_rollback() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR ROLLBACK t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordRollback "ROLLBACK")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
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
fn update_or_fail() {
  assert_tree!(
    SqliteDialect,
    "UPDATE OR FAIL t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (Identifier "FAIL")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
