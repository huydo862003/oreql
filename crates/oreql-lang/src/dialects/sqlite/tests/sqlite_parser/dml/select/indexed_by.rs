use super::*;

/// SELECT with INDEXED BY hints the query planner to use a specific index
#[test]
#[ignore]
fn select_indexed_by() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t INDEXED BY idx WHERE a = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (KeywordIndexedBy "INDEXED BY")
    (Whitespace " ")
    (Identifier "idx"))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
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

/* NOT INDEXED */

/// SELECT with NOT INDEXED prevents the query planner from using any index
#[test]
#[ignore]
fn select_not_indexed() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t NOT INDEXED",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (Identifier "INDEXED")))"#
  );
}
