use super::*;

/// Redshift CREATE GROUP g WITH USER u1, u2
#[test]
fn redshift__create_group__with_user__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE GROUP g WITH USER u1, u2",
    r#"(CreateGroupStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "g")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "u1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "u2"))"#
  );
}

/// Redshift CREATE MODEL m FROM (SELECT ...) TARGET col
#[test]
fn redshift__create_model__from_select__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE MODEL m FROM (SELECT a FROM t) TARGET a",
    r#"(CreateModelStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (Whitespace " ")
  (Identifier "m")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (LParen "(")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (RParen ")")
  (Whitespace " ")
  (Identifier "TARGET")
  (Whitespace " ")
  (Identifier "a"))"#
  );
}
