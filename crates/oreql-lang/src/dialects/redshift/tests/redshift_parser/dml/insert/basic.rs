use super::*;

#[test]
fn redshift__insert__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "INSERT INTO t (id, name) VALUES (1, 'alice')",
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
        (String "'alice'"))
      (RParen ")"))))"#
  );
}

#[test]
fn redshift__insert__default_values__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "INSERT INTO t DEFAULT VALUES",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES")))"#
  );
}

#[test]
fn redshift__insert__schema_qualified__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "INSERT INTO myschema.t (a) VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (DotExpression
      (Whitespace " ")
      (Identifier "myschema")
      (Dot ".")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (Identifier "a")
    (RParen ")"))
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
fn redshift__insert__basic__with_default_columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "INSERT INTO t VALUES (DEFAULT, 'hello', 42)",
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
      (KeywordDefault "DEFAULT")
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'hello'"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "42"))
      (RParen ")"))))"#
  );
}
