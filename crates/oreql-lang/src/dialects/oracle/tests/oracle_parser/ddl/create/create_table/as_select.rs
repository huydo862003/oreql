use super::*;

#[test]
fn oracle__create_table__as_select__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t AS SELECT a FROM u",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (Whitespace " ")
      (KeywordA "a"))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "u"))))))"#
  );
}
