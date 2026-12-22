use super::*;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};
use std::sync::LazyLock;

struct ParityTestDialect;

impl DialectParser for ParityTestDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<ParityTestDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<ParityTestDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

#[test]
fn base__data_types__type_keyword_group_parity__should_match() {
  let config = ParityTestDialect::parser_config();
  let mut count = 0usize;
  for kind in enumset::EnumSet::<OreqlSyntaxKind>::all() {
    let in_group = kind.is_type_keyword_group();
    let in_config = config.data_type_keywords.contains(kind);
    assert_eq!(
      in_group, in_config,
      "TypeKeywordGroup vs base data_type_keywords mismatch for {:?}",
      kind
    );
    if in_group {
      count += 1;
    }
  }
  assert_eq!(count, 181);
}

#[test]
fn base__data_types__non_type_keywords_excluded_from_group__should_parse() {
  for non_type in [
    OreqlSyntaxKind::KeywordNull,
    OreqlSyntaxKind::KeywordNothing,
    OreqlSyntaxKind::KeywordDynamic,
    OreqlSyntaxKind::KeywordRange,
    OreqlSyntaxKind::KeywordUnion,
    OreqlSyntaxKind::KeywordUnknown,
    OreqlSyntaxKind::KeywordTable,
  ] {
    assert!(
      !non_type.is_type_keyword_group(),
      "{:?} must not be in TypeKeywordGroup",
      non_type
    );
  }
}

#[test]
fn base__data_types__newly_wired_types_tokenize_and_parse__should_parse() {
  assert_tree!(
    "CREATE TABLE t (a DATE32, b DATETIME64(3), c TIME_NS, d TIMESTAMP_S, e TIMESTAMP_MS, f TIMESTAMP_NS)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordDate32 "DATE32")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordDatetime64 "DATETIME64")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "3"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordTimeNs "TIME_NS")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordTimestampS "TIMESTAMP_S")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordTimestampMs "TIMESTAMP_MS")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (KeywordTimestampNs "TIMESTAMP_NS")))
  (RParen ")"))"#
  );
}

#[test]
fn base__data_types__contextual_keywords_remain_valid_identifiers__should_parse() {
  assert_expression!(
    "x IS UNKNOWN",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordUnknown "UNKNOWN"))"#
  );
  assert_tree!(
    "CREATE TABLE t (id INT) ROW_FORMAT = DYNAMIC",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (RowFormatProperty
    (Whitespace " ")
    (KeywordRowFormatUnderscore "ROW_FORMAT")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (KeywordDynamic "DYNAMIC")))"#
  );
}

struct DgtAndSpaceStructDialect;

impl DialectParser for DgtAndSpaceStructDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<DgtAndSpaceStructDialect>> =
      LazyLock::new(|| {
        DialectTokenizerConfig::builder()
          .with_operators(oreql_utils::TrieMap::from_entries(&[
            (b"<", OreqlSyntaxKind::Lt),
            (b">", OreqlSyntaxKind::Gt),
            (b">>", OreqlSyntaxKind::DGt),
          ]))
          .build()
      });
    &CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<DgtAndSpaceStructDialect>> = LazyLock::new(|| {
      DialectParserConfig::builder()
        .with_allow_space_separated_struct_fields(true)
        .build()
    });
    &CONFIG
  }
}

#[test]
fn base__data_types__part_a_new_types__should_parse() {
  assert_tree!(
    "CREATE TABLE t (a BYTES, b UINT8, c FLOAT64, d TUPLE(INT, STRING), e TIMESTAMP_TZ, f QDIGEST)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordBytes "BYTES")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordUint8 "UINT8")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordFloat64 "FLOAT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordTuple "TUPLE")
      (DataTypeParameter
        (LParen "(")
        (KeywordInt "INT")
        (Comma ",")
        (Whitespace " ")
        (KeywordString "STRING")
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordTimestampTz "TIMESTAMP_TZ")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (KeywordQdigest "QDIGEST")))
  (RParen ")"))"#
  );
}

#[test]
fn base__data_types__dgt_split_and_space_separated_struct_fields__should_parse() {
  assert_tree!(
    DgtAndSpaceStructDialect,
    "CREATE TABLE t (a ARRAY<STRUCT<x INT, y STRING>>)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordArray "ARRAY")
      (Lt "<")
      (DataType
        (KeywordStruct "STRUCT")
        (Lt "<")
        (ColumnDefinition
          (Identifier "x")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT")))
        (Comma ",")
        (ColumnDefinition
          (Whitespace " ")
          (Identifier "y")
          (DataType
            (Whitespace " ")
            (KeywordString "STRING")))
        (Gt ">"))
      (Gt ">")))
  (RParen ")"))"#
  );
}
