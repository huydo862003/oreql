use super::*;

#[test]
fn oracle__select__versions_between_scn__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id, name FROM emp VERSIONS BETWEEN SCN MINVALUE AND MAXVALUE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (VersionsBetweenExpression
        (TableReference
          (Whitespace " ")
          (Identifier "emp"))
        (Whitespace " ")
        (KeywordVersions "VERSIONS")
        (Whitespace " ")
        (KeywordBetween "BETWEEN")
        (Whitespace " ")
        (Identifier "SCN")
        (BinaryExpression
          (Whitespace " ")
          (KeywordMinvalue "MINVALUE")
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (Whitespace " ")
          (KeywordMaxvalue "MAXVALUE"))))))"#
  );
}
