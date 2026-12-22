use super::*;

/// :: (double colon) is a Postgres-specific cast operator
/// In T-SQL, this tokenizes as DColon but has no parser support
#[test]
fn tsql__expressions__pg_cast__not_supported__dcolon_tokenizes() {
  assert_token_stream!(
    TsqlDialect,
    "::",
    r#"(DColon "::")
(Eof "")"#
  );
}

/// @> (contains) is a Postgres array/JSONB operator: not in T-SQL
/// Tokenizes as two separate tokens: @ and >
#[test]
fn tsql__expressions__pg_contains__not_supported__tokenizes_as_at_and_gt() {
  assert_token_stream!(
    TsqlDialect,
    "@>",
    r#"(At "@")
(Gt ">")
(Eof "")"#
  );
}

/// <@ (is contained by) is a Postgres array/JSONB operator: not in T-SQL
/// Tokenizes as two separate tokens: < and @
#[test]
fn tsql__expressions__pg_contained_by__not_supported__tokenizes_as_lt_and_at() {
  assert_token_stream!(
    TsqlDialect,
    "<@",
    r#"(Lt "<")
(At "@")
(Eof "")"#
  );
}
