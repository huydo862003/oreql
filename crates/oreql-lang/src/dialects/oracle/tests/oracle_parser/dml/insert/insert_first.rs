use super::*;

#[test]
fn oracle__insert__insert_first_when_else__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT FIRST WHEN x > 0 THEN INTO t1 VALUES (x) ELSE INTO t2 VALUES (x) SELECT x FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordFirst "FIRST")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordThen "THEN")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t1")))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "x")
      (RParen ")")))
  (Whitespace " ")
  (KeywordElse "ELSE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t2")))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "x")
      (RParen ")")))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "x")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "src"))))))"#
  );
}
