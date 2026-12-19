use super::*;

/// Oracle INSERT ALL - multi-table insert
#[test]
fn oracle__insert_all__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT ALL INTO t1 (a) VALUES (1) INTO t2 (b) VALUES (2) SELECT * FROM DUAL",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordAll "ALL")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t1"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (KeywordA "a"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t2"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "b"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (RParen ")")))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (StarExpression
        (Whitespace " ")
        (Star "*")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "DUAL"))))))"#
  );
}

/// Oracle INSERT with RETURNING INTO
#[test]
fn oracle__insert__returning_into__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT INTO t (a) VALUES (1) RETURNING id INTO v_id",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (KeywordA "a"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id")))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "v_id"))))"#
  );
}
