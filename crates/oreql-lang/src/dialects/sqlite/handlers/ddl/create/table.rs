use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SqliteDialect;

/// [Backbone handler] Parse `WITHOUT ROWID, STRICT` and other post-schema table options
///
/// SQLite allows multiple options separated by commas (e.g. `WITHOUT ROWID, STRICT`)
pub fn parse_sqlite_create_table_post_schema(context: &mut ParserContext<'_>) {
  let properties = &SqliteDialect::parser_config().create_table_post_schema_properties;
  if properties.match_prefix::<SqliteDialect>(context).is_none() {
    return;
  }
  loop {
    context.parse_dispatch::<SqliteDialect>(properties);
    if context.is_at_significant_kind::<SqliteDialect>(OreqlSyntaxKind::Comma) {
      let after_comma = context.get_token_index_of_nth_significant::<SqliteDialect>(1);
      if properties
        .match_prefix_from::<SqliteDialect>(context, after_comma)
        .is_some()
      {
        context.eat_next_significant_token::<SqliteDialect>();
        continue;
      }
    }
    break;
  }
}
