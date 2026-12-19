use super::*;

#[test]
fn oracle__create_view__if_not_exists__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE VIEW IF NOT EXISTS v AS SELECT a FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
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
          (Identifier "t"))))))"#
  );
}
