use super::*;

/// Hive INSERT INTO TABLE t VALUES - Hive 0.14+
#[test]
fn hive__insert__into_table_values__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO TABLE t VALUES (1, 'a'), (2, 'b')",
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
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'b'"))
      (RParen ")"))))"#
  );
}

/// Hive INSERT INTO TABLE t SELECT
#[test]
fn hive__insert__into_table_select__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO TABLE t SELECT a, b FROM src",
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

/// Hive INSERT INTO TABLE t PARTITION (dt='2024') SELECT
#[test]
fn hive__insert__into_table_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT INTO TABLE t PARTITION (dt='2024') SELECT a FROM src",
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
