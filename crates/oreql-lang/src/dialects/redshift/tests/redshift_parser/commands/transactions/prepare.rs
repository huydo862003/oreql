use super::*;

#[test]
fn redshift__prepare__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "PREPARE mystmt AS SELECT a FROM t WHERE id = $1",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "mystmt")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordWhere "WHERE")
  (Whitespace " ")
  (Identifier "id")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Variable "$")
  (Number "1"))"#
  );
}
