use super::*;

#[test]
fn mysql__create_view__definer_and_cascaded_check_option__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE DEFINER = 'root'@'localhost' VIEW v_t AS SELECT id FROM t WITH CASCADED CHECK OPTION",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDefiner "DEFINER")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'root'"))
  (At "@")
  (StringLiteral
    (String "'localhost'"))
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v_t"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (ColumnReference
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t")))))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordCascaded "CASCADED")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (Whitespace " ")
  (KeywordOption "OPTION"))"#
  );
}
