use super::*;

/// BigQuery INSERT INTO ... VALUES
#[test]
fn bigquery__insert__values__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "INSERT INTO t VALUES (1, 'a')",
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
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))))"#
  );
}

/// BigQuery INSERT ... SELECT: insert query results
#[test]
fn bigquery__insert__select__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "INSERT INTO t SELECT id, name FROM source",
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
        (Identifier "id")
        (Comma ",")
        (Whitespace " ")
        (Identifier "name")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (KeywordSource "source")))))"#
  );
}

/// BigQuery INSERT INTO t (cols) VALUES (...) with explicit column list and multi-row
#[test]
fn bigquery__insert__with_cols_and_multi_row__should_parse() {
  // with column list
  assert_tree!(
    BigqueryDialect,
    "INSERT INTO t (id, name) VALUES (1, 'a')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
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
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))))"#
  );
  // multi-row
  assert_tree!(
    BigqueryDialect,
    "INSERT INTO t VALUES (1), (2)",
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))
    (Comma ",")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (RParen ")"))))"#
  );
  // INSERT INTO t (cols) SELECT
  assert_tree!(
    BigqueryDialect,
    "INSERT INTO t (id) SELECT id FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// BigQuery INSERT INTO t VALUES (DEFAULT) - DEFAULT keyword in values
#[test]
fn bigquery__insert__values_default__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "INSERT INTO t VALUES (DEFAULT)",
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (KeywordDefault "DEFAULT")
      (RParen ")"))))"#
  );
}
