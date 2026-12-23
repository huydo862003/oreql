use super::*;

#[test]
fn duckdb__tokenizer__keywords__select_from_where__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "SELECT FROM WHERE GROUP BY HAVING ORDER LIMIT OFFSET",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(KeywordFrom "FROM")
(Whitespace " ")
(KeywordWhere "WHERE")
(Whitespace " ")
(KeywordGroupBy "GROUP BY")
(Whitespace " ")
(KeywordHaving "HAVING")
(Whitespace " ")
(Identifier "ORDER")
(Whitespace " ")
(KeywordLimit "LIMIT")
(Whitespace " ")
(KeywordOffset "OFFSET")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__qualify__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "QUALIFY",
    r#"(KeywordQualify "QUALIFY")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__pivot_unpivot__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "PIVOT UNPIVOT",
    r#"(KeywordPivot "PIVOT")
(Whitespace " ")
(KeywordUnpivot "UNPIVOT")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__sample__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "USING SAMPLE TABLESAMPLE RESERVOIR BERNOULLI SYSTEM",
    r#"(KeywordUsing "USING")
(Whitespace " ")
(KeywordSample "SAMPLE")
(Whitespace " ")
(KeywordTableSample "TABLESAMPLE")
(Whitespace " ")
(KeywordReservoir "RESERVOIR")
(Whitespace " ")
(KeywordBernoulli "BERNOULLI")
(Whitespace " ")
(Identifier "SYSTEM")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__columns__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "COLUMNS EXCLUDE REPLACE",
    r#"(KeywordColumns "COLUMNS")
(Whitespace " ")
(KeywordExclude "EXCLUDE")
(Whitespace " ")
(KeywordReplace "REPLACE")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__keywords__asof__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "ASOF",
    r#"(KeywordAsof "ASOF")
(Eof "")"#
  );
}
