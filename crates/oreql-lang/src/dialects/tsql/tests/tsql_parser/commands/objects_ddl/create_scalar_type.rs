use super::*;

#[test]
fn tsql__commands__create_scalar_type__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TYPE dbo.ssn FROM VARCHAR(11) NOT NULL",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (TypeReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "ssn"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "11"))
      (RParen ")")))
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}
