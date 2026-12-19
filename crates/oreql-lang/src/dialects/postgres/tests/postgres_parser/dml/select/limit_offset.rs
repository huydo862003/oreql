use super::*;

/// LIMIT clause only
#[test]
fn postgres__select__limit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t LIMIT 10",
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
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

/// LIMIT with OFFSET
#[test]
fn postgres__select__limit_offset__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t LIMIT 10 OFFSET 5",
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
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

/// OFFSET only
#[test]
fn postgres__select__offset__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t OFFSET 5",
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
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

/// FETCH FIRST n ROWS ONLY
#[test]
fn postgres__select__fetch_first_rows_only__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t FETCH FIRST 10 ROWS ONLY",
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
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );
}

/// FETCH NEXT 1 ROW ONLY
#[test]
fn postgres__select__fetch_next_row_only__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM t FETCH NEXT 1 ROW ONLY",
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
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordNext "NEXT")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );
}
