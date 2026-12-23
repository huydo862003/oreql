use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] USER [2] name [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties, e.g password options, connection limits
  #[inline]
  pub fn parse_create_user<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCreate));
    self.eat_next_significant_token::<D>(); // CREATE

    // [1] prefix modifiers via dispatch
    D::parse_create_user_prefix_modifier(self);

    self.expect::<D>(
      OreqlSyntaxKind::KeywordUser,
      OreqlDiagnosticKind::ExpectedToken { expected: "USER" },
    );

    // [2] postfix modifiers via dispatch, e.g `IF NOT EXISTS`
    D::parse_create_user_postfix_modifier(self);

    // User name
    D::parse_name_reference(self);

    // [3] post-name properties via dispatch
    D::parse_create_user_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateUserStatement);
  }

  /// [Backbone] Parse prefix modifiers before `USER`
  #[inline]
  pub fn parse_create_user_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `USER`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_user_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `CREATE USER`
  #[inline]
  pub fn parse_create_user_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /// [Backbone] Parse `CREATE [1] ROLE [2] name [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties, e.g `EXTERNALID`, authorization options
  #[inline]
  pub fn parse_create_role<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCreate));
    self.eat_next_significant_token::<D>(); // CREATE

    // [1] prefix modifiers via dispatch
    D::parse_create_role_prefix_modifier(self);

    self.expect::<D>(
      OreqlSyntaxKind::KeywordRole,
      OreqlDiagnosticKind::ExpectedToken { expected: "ROLE" },
    );

    // [2] postfix modifiers via dispatch, e.g `IF NOT EXISTS`
    D::parse_create_role_postfix_modifier(self);

    // Role name
    D::parse_name_reference(self);

    // [3] post-name properties via dispatch
    D::parse_create_role_properties(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateRoleStatement);
  }

  /// [Backbone] Parse prefix modifiers before `ROLE`
  #[inline]
  pub fn parse_create_role_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `ROLE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_role_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-name properties for `CREATE ROLE`
  #[inline]
  pub fn parse_create_role_properties<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }
}
