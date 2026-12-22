use super::*;

#[test]
fn hive__insert__overwrite_directory__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT OVERWRITE DIRECTORY '/tmp/output' SELECT id FROM t",
    r#"(InsertOverwriteDirectoryStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordDirectory "DIRECTORY")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/output'"))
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
        (Identifier "t")))))"#
  );
}

#[test]
fn hive__insert__multi_from__into__should_parse() {
  assert_tree!(
    HiveDialect,
    "FROM src INSERT INTO t1 SELECT a, b INSERT INTO t2 SELECT c, d",
    r#"(MultiInsertStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t1")
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t2")
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "c")
      (Comma ",")
      (Whitespace " ")
      (Identifier "d"))))"#
  );
}

#[test]
fn hive__insert__multi_from__overwrite__should_parse() {
  assert_tree!(
    HiveDialect,
    "FROM src INSERT OVERWRITE TABLE t1 SELECT a INSERT INTO TABLE t2 SELECT b",
    r#"(MultiInsertStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "b"))))"#
  );
}

#[test]
fn hive__insert__keywords_as_table_name__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO show VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordShow "show"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__insert__multi_partition_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO t PARTITION (year=2024, month=1) SELECT id FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "year")
      (Operator
        (Eq "="))
      (NumberLiteral
        (Number "2024")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "month")
      (Operator
        (Eq "="))
      (NumberLiteral
        (Number "1")))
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

#[test]
fn hive__insert__function_in_values__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO t VALUES (UNIX_TIMESTAMP(), 'x')",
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
      (CallExpression
        (Identifier "UNIX_TIMESTAMP")
        (LParen "(")
        (RParen ")"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'x'"))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__insert__with_cte__should_parse() {
  assert_tree!(
    HiveDialect,
    "WITH cte AS (SELECT id FROM src) INSERT INTO t SELECT id FROM cte",
    r#"(InsertStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "id")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "src"))))
      (RParen ")")))
  (Whitespace " ")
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
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "cte")))))"#
  );
}

#[test]
fn hive__insert__into_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO t PARTITION (dt='2024-01-01') SELECT id FROM src",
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
        (Eq "="))
      (StringLiteral
        (String "'2024-01-01'")))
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

#[test]
fn hive__insert__overwrite_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT OVERWRITE TABLE t PARTITION (dt='2024-01-01') SELECT id FROM src",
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
        (String "'2024-01-01'")))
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

#[test]
fn hive__insert__into_values__should_parse() {
  assert_tree!(
    HiveDialect,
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

#[test]
fn hive__insert__overwrite__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT OVERWRITE TABLE t SELECT id FROM src",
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
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

#[test]
fn hive__insert__into_select__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO t SELECT id FROM src",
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
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}
