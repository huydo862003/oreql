use super::*;

/// INSERT INTO with VALUES clause containing multiple columns
#[test]
fn sqlite__insert__values__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}

/* column list */

/// INSERT INTO with explicit column list and VALUES
#[test]
fn sqlite__insert__with_column_list__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t (a, b) VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}

/* insert from select */

/// INSERT INTO with a SELECT subquery as the data source
#[test]
fn sqlite__insert__from_select__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t SELECT a FROM s",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/* default values */
