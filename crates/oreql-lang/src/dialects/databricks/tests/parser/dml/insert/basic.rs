use super::*;

/// Databricks INSERT OVERWRITE DIRECTORY
#[test]
fn databricks__insert__overwrite_directory__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT OVERWRITE DIRECTORY '/path' USING PARQUET SELECT * FROM t",
    r#"(InsertDirectoryStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordDirectory "DIRECTORY")
  (StringLiteral
    (Whitespace " ")
    (String "'/path'"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "PARQUET")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// Databricks INSERT INTO t VALUES (...)
#[test]
fn databricks__insert__values__should_parse() {
  assert_tree!(
    DatabricksDialect,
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

/// Databricks INSERT INTO t (cols) SELECT
#[test]
fn databricks__insert__select__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT INTO t (id, name) SELECT id, name FROM src",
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
        (Identifier "src")))))"#
  );
}

/// Databricks INSERT INTO t BY NAME SELECT
#[test]
fn databricks__insert__by_name__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT INTO t BY NAME SELECT a, b FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Identifier "NAME")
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

/// Databricks INSERT WITH SCHEMA EVOLUTION INTO t SELECT
#[test]
fn databricks__insert__with_schema_evolution__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT WITH SCHEMA EVOLUTION INTO t SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "EVOLUTION")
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
        (Identifier "src")))))"#
  );
}

/// Databricks INSERT INTO t REPLACE WHERE dt > '2024-01-01' SELECT
#[test]
fn databricks__insert__replace_where__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT INTO t REPLACE WHERE dt > '2024-01-01' SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "dt")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (StringLiteral
      (Whitespace " ")
      (String "'2024-01-01'")))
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

/// Databricks INSERT OVERWRITE TABLE t PARTITION (dt='2024') SELECT
#[test]
fn databricks__insert__overwrite_partition__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT OVERWRITE TABLE t PARTITION (dt='2024') SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IntoClause
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "dt")
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'2024'")))
    (RParen ")"))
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

/// Databricks INSERT OVERWRITE TABLE t SELECT
#[test]
fn databricks__insert__overwrite_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT OVERWRITE TABLE t SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IntoClause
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
        (Identifier "src")))))"#
  );
}

/// Databricks INSERT OVERWRITE REPLACE WHERE: conditional replace
#[test]
fn databricks__insert__overwrite_replace_where__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT OVERWRITE t REPLACE WHERE id > 10 SELECT * FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (IntoClause
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "id")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// Databricks INSERT OVERWRITE t REPLACE USING SELECT
#[test]
fn databricks__insert__overwrite_replace_using__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT OVERWRITE t REPLACE USING SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (IntoClause
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordUsing "USING")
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

/// Databricks INSERT INTO t PARTITION (dt = '2024-01-01') SELECT * FROM s
#[test]
fn databricks__dml__insert_into_partition__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT INTO t PARTITION (dt = '2024-01-01') SELECT * FROM s",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "dt")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-01'")))
    (RParen ")"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// Databricks INSERT OVERWRITE t REPLACE ON (cols) SELECT
#[test]
fn databricks__insert__overwrite_replace_on__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "INSERT OVERWRITE t REPLACE ON (id, dt) SELECT a FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (IntoClause
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordOn "ON")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "dt")
    (RParen ")"))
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
