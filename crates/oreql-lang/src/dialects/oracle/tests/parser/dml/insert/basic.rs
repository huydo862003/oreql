use super::*;

/// Oracle basic INSERT INTO t VALUES (...)
#[test]
fn oracle__insert__basic__should_parse() {
  assert_tree!(
    OracleDialect,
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

/// Oracle INSERT INTO t VALUES (seq.nextval, ...)
#[test]
fn oracle__insert__sequence_nextval__should_parse() {
  assert_tree!(
    OracleDialect,
    "INSERT INTO t VALUES (seq.nextval, 'foo')",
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
      (DotExpression
        (Identifier "seq")
        (Dot ".")
        (Identifier "nextval"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'foo'"))
      (RParen ")"))))"#
  );
}

/// Oracle INSERT INTO t VALUES (DEFAULT)
#[test]
fn oracle__insert__default_in_values__should_parse() {
  assert_tree!(
    OracleDialect,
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
