use super::*;

/// SELECT DISTINCT
#[test]
fn postgres__select__distinct__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT DISTINCT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// SELECT DISTINCT with multiple columns
#[test]
fn postgres__select__distinct_multi_col__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT DISTINCT a, b FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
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
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// SELECT DISTINCT ON (col) - Postgres-style distinct on specific column
#[test]
fn postgres__select__distinct_on__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT DISTINCT ON (dept) name, dept FROM employees ORDER BY dept, salary DESC",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (LParen "(")
      (Identifier "dept")
      (RParen ")"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "name"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "dept")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "employees"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "dept"))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "salary")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC")))))"#
  );
}
