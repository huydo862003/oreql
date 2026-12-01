mod database;
mod function;
mod index;
mod procedure;
mod schema;
mod sequence;
mod table;
pub use table::{
  CreateTableConfig, CreateTableConflictGroupsConfig, CreateTablePostAliasConfig,
  CreateTablePostBodyConfig, CreateTablePostNameConfig, CreateTablePostSchemaConfig,
  CreateTablePostfixModifierConfig, CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
};
mod trigger;
mod r#type;
mod view;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::DialectParserConfig;
use crate::dialects::parse::context::ParserContext;

impl ParserContext<'_> {
  /// Parse a `CREATE ...` statement by peeking ahead to identify the creatable object kind
  #[inline]
  pub fn parse_create<D: DialectParser>(&mut self, config: &DialectParserConfig) {
    let config = config.creatable_object_keywords;
    debug_assert_eq!(
      D::peek_next_significant_token(self).kind,
      OreqlSyntaxKind::KeywordCreate,
      "parse_create called on non-CREATE token"
    );

    let mut index = 0;
    loop {
      let kind = D::peek_nth_token(self, index).kind;
      if config.contains(kind) {
        return match kind {
          OreqlSyntaxKind::KeywordTable => D::parse_create_table(self),
          OreqlSyntaxKind::KeywordView => D::parse_create_view(self),
          OreqlSyntaxKind::KeywordIndex => D::parse_create_index(self),
          OreqlSyntaxKind::KeywordDatabase => D::parse_create_database(self),
          OreqlSyntaxKind::KeywordSchema => D::parse_create_schema(self),
          OreqlSyntaxKind::KeywordSequence => D::parse_create_sequence(self),
          OreqlSyntaxKind::KeywordFunction => D::parse_create_function(self),
          OreqlSyntaxKind::KeywordProcedure => D::parse_create_procedure(self),
          OreqlSyntaxKind::KeywordTrigger => D::parse_create_trigger(self),
          OreqlSyntaxKind::KeywordType => D::parse_create_type(self),
          _ => todo!("parse_create_object"),
        };
      }
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      ) {
        todo!("unexpected end of CREATE")
      }
      index += 1;
    }
  }
}
