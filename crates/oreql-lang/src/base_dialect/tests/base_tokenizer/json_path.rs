use std::sync::LazyLock;

use crate::OreqlSyntaxKind;
use crate::assert_json_path_tokens;
use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};

struct TestDialect;
impl DialectParser for TestDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<TestDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<TestDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

/// Basic JSONPath: $.store.book[0].author
#[test]
fn base__json_path__basic__should_tokenize() {
  assert_json_path_tokens!(
    TestDialect,
    "$.store.book[0].author",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::Dot, "."),
      (OreqlSyntaxKind::Identifier, "store"),
      (OreqlSyntaxKind::Dot, "."),
      (OreqlSyntaxKind::Identifier, "book"),
      (OreqlSyntaxKind::LBracket, "["),
      (OreqlSyntaxKind::Number, "0"),
      (OreqlSyntaxKind::RBracket, "]"),
      (OreqlSyntaxKind::Dot, "."),
      (OreqlSyntaxKind::Identifier, "author"),
    ]
  );
}

/// Wildcard: $[*]
#[test]
fn base__json_path__wildcard__should_tokenize() {
  assert_json_path_tokens!(
    TestDialect,
    "$[*]",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::LBracket, "["),
      (OreqlSyntaxKind::Star, "*"),
      (OreqlSyntaxKind::RBracket, "]"),
    ]
  );
}

/// Quoted key: $['key with spaces']
#[test]
fn base__json_path__quoted_key__should_tokenize() {
  assert_json_path_tokens!(
    TestDialect,
    "$['key with spaces']",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::LBracket, "["),
      (
        OreqlSyntaxKind::String,
        "'key with spaces'"
      ),
      (OreqlSyntaxKind::RBracket, "]"),
    ]
  );
}

/// Recursive descent: $..name (tokenized as two dots)
#[test]
fn base__json_path__recursive_descent__should_tokenize() {
  let tokens = crate::tests::utils::tokenize_json_path::<TestDialect>("$..name");
  assert_eq!(tokens[0].0, OreqlSyntaxKind::Dollar);
  assert_eq!(tokens[1].0, OreqlSyntaxKind::Dot);
  assert_eq!(tokens[2].0, OreqlSyntaxKind::Dot);
  assert_eq!(tokens[3].1, "name");
}

/// Numeric index: $[42]
#[test]
fn base__json_path__numeric_index__should_tokenize() {
  assert_json_path_tokens!(
    TestDialect,
    "$[42]",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::LBracket, "["),
      (OreqlSyntaxKind::Number, "42"),
      (OreqlSyntaxKind::RBracket, "]"),
    ]
  );
}
