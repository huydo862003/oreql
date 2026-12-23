use super::*;

#[test]
fn tsql__alter_table__alter_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE t ALTER COLUMN c VARCHAR(50) NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
