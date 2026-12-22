use super::*;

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
