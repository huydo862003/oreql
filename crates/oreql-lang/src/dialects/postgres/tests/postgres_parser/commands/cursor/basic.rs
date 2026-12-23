use super::*;

#[test]
fn postgres__cursor__declare__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE c1 CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "c1")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn postgres__cursor__fetch__should_parse() {
  assert_tree!(
    PostgresDialect,
    "FETCH NEXT FROM c1",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "c1"))"#
  );
}

#[test]
fn postgres__execute__prepared__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXECUTE my_plan(1, 2)",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "my_plan")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}
