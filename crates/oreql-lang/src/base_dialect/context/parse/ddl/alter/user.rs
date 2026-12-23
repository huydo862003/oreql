use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse `ALTER USER [1] name [2]`
  ///
  /// - [1] postfix modifiers, e.g `IF EXISTS`
  /// - [2] post-name properties, e.g password options, connection limits
  ///
  /// Cursor is at `USER` (ALTER already consumed by the outer alter dispatcher)
  #[inline]
  pub fn parse_alter_user<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUser));
    self.eat_next_significant_token::<D>(); // USER

    // [1] postfix modifiers via dispatch, e.g `IF EXISTS`
    D::parse_alter_user_postfix_modifier(self);

    // User name
    D::parse_name_reference(self);

    // [2] post-name properties via dispatch
    D::parse_alter_user_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterUserStatement);
  }

  /// [Backbone] Parse postfix modifiers after `ALTER USER`, e.g `IF EXISTS`
  #[inline]
  pub fn parse_alter_user_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `ALTER USER`
  #[inline]
  pub fn parse_alter_user_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse `ALTER ROLE [1] name [2]`
  ///
  /// - [1] postfix modifiers, e.g `IF EXISTS`
  /// - [2] post-name properties, e.g `EXTERNALID`, `RENAME TO`, authorization options
  ///
  /// Cursor is at `ROLE` (ALTER already consumed by the outer alter dispatcher)
  #[inline]
  pub fn parse_alter_role<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRole));
    self.eat_next_significant_token::<D>(); // ROLE

    // [1] postfix modifiers via dispatch, e.g `IF EXISTS`
    D::parse_alter_role_postfix_modifier(self);

    // Role name
    D::parse_name_reference(self);

    // [2] post-name properties via dispatch
    D::parse_alter_role_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterRoleStatement);
  }

  /// [Backbone] Parse postfix modifiers after `ALTER ROLE`, e.g `IF EXISTS`
  #[inline]
  pub fn parse_alter_role_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `ALTER ROLE`
  #[inline]
  pub fn parse_alter_role_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }
}
