//! The small enums that select a form of a correlation.
//!
//! Design point C5 (`PLAN.md`).

/// The direction of the heat flow between the wall and the fluid. Some correlations of
/// internal flow (Dittus-Boelter) use another Prandtl exponent for each direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HeatFlow {
    /// The wall heats the fluid (the wall is hotter than the bulk of the fluid).
    ToFluid,
    /// The wall cools the fluid (the wall is colder than the bulk of the fluid).
    FromFluid,
}

/// The layout of the tubes of a tube bank in cross flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TubeLayout {
    /// In-line tubes: each tube is directly behind the tube of the row before it.
    Aligned,
    /// Staggered tubes: each row is moved by half the transverse pitch.
    Staggered,
}
