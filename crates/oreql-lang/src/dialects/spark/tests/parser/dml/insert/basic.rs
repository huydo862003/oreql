use super::*;

/// INSERT INTO t VALUES (...)
#[test]
fn spark__insert__into_values__should_parse() {
  assert_tree!(
    SparkDialect,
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

/// INSERT INTO t SELECT
#[test]
fn spark__insert__into_select__should_parse() {
  assert_tree!(
    SparkDialect,
    "INSERT INTO t SELECT a, b FROM src",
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
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// INSERT INTO t PARTITION (dt='2024') SELECT - ErrorNode (PARTITION not supported in INSERT)
#[test]
fn spark__insert__into_partition_select__should_parse() {
  assert_tree!(
    SparkDialect,
    "INSERT INTO t PARTITION (dt='2024') SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ErrorNode
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (LParen "(")
    (Identifier "dt")
    (Eq "=")
    (String "'2024'")
    (RParen ")")
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Identifier "a")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "src")))"#
  );
}

/// Spark INSERT INTO TABLE t VALUES - TABLE keyword between INTO and name
#[test]
fn spark__insert__into_table_values__should_parse() {
  assert_tree!(
    SparkDialect,
    "INSERT INTO TABLE t VALUES (1, 'a')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableAliasExpression
      (Whitespace " ")
      (KeywordTable "TABLE")
      (Whitespace " ")
      (Identifier "t")))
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

/// Spark INSERT INTO TABLE t SELECT
#[test]
fn spark__insert__into_table_select__should_parse() {
  assert_tree!(
    SparkDialect,
    "INSERT INTO TABLE t SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableAliasExpression
      (Whitespace " ")
      (KeywordTable "TABLE")
      (Whitespace " ")
      (Identifier "t")))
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
        (Identifier "src")))))"#
  );
}
