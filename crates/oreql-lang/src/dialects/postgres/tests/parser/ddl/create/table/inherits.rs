use super::*;

#[test]
fn postgres__create_table__inherits_empty_columns__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE child () INHERITS (parent)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "child")
  (Whitespace " ")
  (LParen "(")
  (RParen ")")
  (InheritsProperty
    (Whitespace " ")
    (KeywordInherits "INHERITS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "parent")
    (RParen ")")))"#
  );
}

#[test]
fn postgres__create_table__inherits_and_with__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE child (c INT) INHERITS (parent) WITH (fillfactor = 70)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "child")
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
    (Identifier "parent")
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

#[test]
fn postgres__create_table__inherits_multiple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE child (c TEXT) INHERITS (parent1, parent2)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "child")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (InheritsProperty
    (Whitespace " ")
    (KeywordInherits "INHERITS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "parent1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "parent2")
    (RParen ")")))"#
  );
}

#[test]
fn postgres__create_table__inherits_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE child (c TEXT) INHERITS (myschema.parent)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "child")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (InheritsProperty
    (Whitespace " ")
    (KeywordInherits "INHERITS")
    (Whitespace " ")
    (LParen "(")
    (DotExpression
      (Identifier "myschema")
      (Dot ".")
      (Identifier "parent"))
    (RParen ")")))"#
  );
}
