use super::*;

/// SELECT with a single literal
#[test]
fn select_literal() {
  assert_tree!(
    SqliteDialect,
    "SELECT 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// SELECT with column list from a table
#[test]
fn select_columns_from_table() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, b FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with star expression selecting all columns
#[test]
fn select_star() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t",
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
      (Identifier "t"))))"#
  );
}

/// SELECT with qualified star expression selecting all columns from a table
#[test]
fn select_qualified_star() {
  assert_tree!(
    SqliteDialect,
    "SELECT t.* FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (QualifiedStarExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "t"))
      (Dot ".")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT with column alias using AS keyword
#[test]
fn select_column_alias() {
  assert_tree!(
    SqliteDialect,
    "SELECT a AS alias FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "alias")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT from multiple tables using comma join
#[test]
fn select_comma_join() {
  assert_tree!(
    SqliteDialect,
    "SELECT a, b FROM t1, t2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t1"))
    (Comma ",")
    (TableReference
      (Whitespace " ")
      (Identifier "t2"))))"#
  );
}

/// SELECT with WHERE clause filtering rows
#[test]
fn select_with_where() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t WHERE a > 1",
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
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
