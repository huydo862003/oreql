use super::*;

#[test]
fn postgres__select__distinct_on__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT DISTINCT ON (dept) dept, name FROM emp",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (LParen "(")
      (Identifier "dept")
      (RParen ")"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "dept"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "emp")))))"#
  );
}
