use super::*;

#[test]
fn postgres__create_table__inherits_and_with__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE child (c INT) INHERITS (parent) WITH (fillfactor = 70)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "child"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (InheritsProperty
    (Whitespace " ")
    (KeywordInherits "INHERITS")
    (Whitespace " ")
    (LParen "(")
    (TableReference
      (Identifier "parent"))
    (RParen ")"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "fillfactor")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "70")))
      (RParen ")"))))"#
  );
}
