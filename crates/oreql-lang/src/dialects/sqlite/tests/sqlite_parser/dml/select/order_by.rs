use super::*;

/// SELECT with ORDER BY clause
#[test]
fn select_order_by() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t ORDER BY a",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a")))))"#
  );
}

/// SELECT with ORDER BY ascending
#[test]
fn select_order_by_asc() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t ORDER BY a ASC",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (OrderByQualifier
        (Whitespace " ")
        (KeywordAsc "ASC")))))"#
  );
}

/// SELECT with ORDER BY descending
#[test]
fn select_order_by_desc() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t ORDER BY a DESC",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}

/// SELECT with ORDER BY nulls first
#[test]
fn select_order_by_nulls_first() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t ORDER BY a NULLS FIRST",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (OrderByQualifier
        (Whitespace " ")
        (KeywordNulls "NULLS")
        (Whitespace " ")
        (KeywordFirst "FIRST")))))"#
  );
}

/// SELECT with ORDER BY nulls last places nulls after non null values
#[test]
#[ignore]
fn select_order_by_nulls_last() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t ORDER BY a NULLS LAST",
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
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (OrderByQualifier
        (Whitespace " ")
        (KeywordNulls "NULLS")
        (Whitespace " ")
        (KeywordLast "LAST")))))"#
  );
}
