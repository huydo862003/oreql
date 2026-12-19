use super::*;

#[test]
fn oracle__create_view__with_columns__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE VIEW v (x, y) AS SELECT a, b FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (Whitespace " ")
      (KeywordA "a")
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))))))"#
  );
}
