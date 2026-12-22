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
      (RParen ")")))
  (Whitespace " ")
  (KeywordLog "LOG")
  (Whitespace " ")
  (Identifier "ERRORS")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "err_t")
  (Whitespace " ")
  (Identifier "REJECT")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Identifier "UNLIMITED"))"#
  );
}

#[test]
fn oracle__insert__log_errors_simple__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT INTO t VALUES (1) LOG ERRORS INTO err_table",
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
      (RParen ")")))
  (Whitespace " ")
  (KeywordLog "LOG")
  (Whitespace " ")
  (Identifier "ERRORS")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "err_table"))"#
  );
}

#[test]
fn oracle__insert__log_errors_reject__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT INTO t VALUES (1) LOG ERRORS REJECT LIMIT 100",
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
      (RParen ")")))
  (Whitespace " ")
  (KeywordLog "LOG")
  (Whitespace " ")
  (Identifier "ERRORS")
  (Whitespace " ")
  (Identifier "REJECT")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (NumberLiteral
    (Whitespace " ")
    (Number "100")))"#
  );
}
