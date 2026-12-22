use super::*;

// MySQL does not support PostgreSQL-style :: cast syntax
// It uses CAST(x AS type) instead: tokenizes as DColon
#[test]
fn mysql__unsupported__pg_cast_uses_dcolon__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "::",
    "(DColon \"::\")\n(Eof \"\")"
  );
}

// HIERARCHYID is a SQL Server type: not a keyword in MySQL, tokenizes as Identifier
#[test]
fn mysql__unsupported__hierarchyid_is_identifier__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "HIERARCHYID",
    "(Identifier \"HIERARCHYID\")\n(Eof \"\")"
  );
}
