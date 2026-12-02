mod database;
mod function;
mod index;
mod procedure;
mod schema;
mod sequence;
mod table;
pub use table::{
  ColumnConstraintsConfig, ColumnDefinitionConflictGroupsConfig, ColumnGeneratedConstraintConfig,
  CreateTableConfig, CreateTableConflictGroupsConfig, CreateTablePostAliasConfig,
  CreateTablePostBodyConfig, CreateTablePostNameConfig, CreateTablePostSchemaConfig,
  CreateTablePostfixModifierConfig, CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
  TableConstraintsConfig,
};
mod trigger;
mod r#type;
mod view;

use oreql_utils::TrieMap;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;

/// Config for [`ParserContext::parse_create`]
pub struct CreateConfig<'a> {
  pub creatable_objects: &'a TrieMap<OreqlSyntaxKind, OreqlSyntaxKind>,
}

impl ParserContext<'_> {
  /// Parse a `CREATE ...` (or dialect `REPLACE ...`) statement by peeking ahead to identify the creatable object kind
  #[inline]
  pub fn parse_create<D: DialectParser>(&mut self, config: &CreateConfig) {
    debug_assert!(
      matches!(
        self.peek_next_significant_token::<D>().kind,
        OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
      ),
      "parse_create called on non-CREATE/REPLACE token"
    );

    let mut index = 0usize;
    loop {
      let kind = self.peek_nth_token::<D>(index).kind;
      if kind.is_trivia_group() {
        index += 1;
        continue;
      }
      if matches!(
        kind,
        OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::Eof
      ) {
        self.synchronize_statement::<D>();
        return;
      }

      if let Some((object_kind, _)) =
        self.match_trie_prefix_at::<D, _>(config.creatable_objects, index)
      {
        return match object_kind {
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

      index += 1;
    }
  }
}
