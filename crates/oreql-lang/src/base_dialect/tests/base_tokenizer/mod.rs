use super::*;

use crate::OreqlStringPool;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};
use crate::tests::utils::{tokenize_and_diagnostic_snapshot, tokenize_snapshot};
use crate::types::OreqlSyntaxKind;
use std::sync::LazyLock;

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

mod comments;
mod delimiters;
mod edge_cases;
mod identifiers;
mod numbers;
mod operators;
mod strings;
mod trivia;
