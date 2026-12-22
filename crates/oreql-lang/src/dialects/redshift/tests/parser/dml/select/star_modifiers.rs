use super::*;

/// Redshift SELECT * EXCLUDE (cols): exclude specific columns from star expansion
#[test]
fn redshift__select__star_exclude__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * EXCLUDE (id, name) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExclude "EXCLUDE")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (Comma ",")
          (Whitespace " ")
          (Identifier "name")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
