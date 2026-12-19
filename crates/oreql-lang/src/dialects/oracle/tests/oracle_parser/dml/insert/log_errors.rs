use super::*;

#[test]
fn oracle__insert__log_errors_reject_limit__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT INTO t (id, name) VALUES (1, 'a') LOG ERRORS INTO err_t REJECT LIMIT UNLIMITED",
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
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name"))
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
      (RParen ")")))
  (Whitespace " ")
  (KeywordLog "LOG")
  (Whitespace " ")
  (Identifier "ERRORS")
  (Whitespace " ")
  (KeywordInto "INTO")
  (TableReference
    (Whitespace " ")
    (Identifier "err_t"))
  (Whitespace " ")
  (Identifier "REJECT")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Identifier "UNLIMITED"))"#
  );
}
