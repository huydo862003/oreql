use super::*;

/// Snowflake => named argument operator tokenizes as FatArrow
#[test]
fn snowflake__tokenizer__operators__fat_arrow__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "=>",
    r#"(FatArrow "=>")
(Eof "")"#
  );
}
