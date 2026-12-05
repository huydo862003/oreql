use std::sync::LazyLock;

use crate::{base_dialect::DialectParserConfig, dialects::SqliteDialect};

pub static SQLITE_PARSER_CONFIG: LazyLock<DialectParserConfig<SqliteDialect>> =
  LazyLock::new(DialectParserConfig::default);
