use super::*;

/// Simple SELECT with column list
#[test]
fn base__select_columns() {
  assert_tree!(
    "SELECT a, b, c FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "c")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// SELECT with expression alias wraps in AliasExpression
#[test]
fn base__select_with_alias() {
  assert_tree!(
    "SELECT a + b AS total FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (Whitespace " ")
        (Identifier "b"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "total")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// SELECT without FROM
#[test]
fn base__select_without_from() {
  assert_tree!(
    "SELECT 1 + 2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (BinaryExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}

/// Bare select-item alias without AS keyword
#[test]
fn base__select_bare_item_alias() {
  assert_tree!(
    "SELECT a total FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (Identifier "total")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Clause keyword after table is not consumed as bare alias
#[test]
fn base__select_clause_keyword_not_parsed_as_bare_alias() {
  assert_tree!(
    "SELECT a FROM t WHERE a > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/// FOR UPDATE clause locks selected rows
#[test]
fn base__select_for_update() {
  assert_tree!(
    "SELECT a FROM t FOR UPDATE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")))"#
  );
}
