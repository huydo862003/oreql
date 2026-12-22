use super::*;

#[test]
fn redshift__vacuum_full__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM FULL t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__create_group__bare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE GROUP mygroup",
    r#"(CreateGroupStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup"))"#
  );
}

#[test]
fn redshift__alter_group__add_user__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER GROUP mygroup ADD USER u1",
    r#"(AlterGroupStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup")
  (AlterGroupAddUserClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "u1")))"#
  );
}

#[test]
fn redshift__create_user__password__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER u1 PASSWORD 'pass'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "u1")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'pass'"))"#
  );
}

#[test]
fn redshift__alter_user__password__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER USER u1 PASSWORD 'newpass'",
    r#"(AlterUserStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "u1")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'newpass'"))"#
  );
}

#[test]
fn redshift__show__search_path__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SHOW search_path",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "search_path"))"#
  );
}

#[test]
fn redshift__set__search_path_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET search_path TO public",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordPublic "public"))"#
  );
}
