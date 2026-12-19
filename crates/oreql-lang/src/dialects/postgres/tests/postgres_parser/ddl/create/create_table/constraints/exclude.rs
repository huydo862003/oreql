use super::*;

#[test]
fn postgres__create_table__exclude_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (c INT, EXCLUDE USING gist (c WITH =))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ExcludeConstraint
    (Whitespace " ")
    (KeywordExclude "EXCLUDE")
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "gist")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "c")
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (Eq "=")
      (RParen ")")))
  (RParen ")"))"#
  );
}
