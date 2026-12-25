//! Least squares adjustment, statistics, error propagation.
//!
//! Reference: `docs/research/math/03-adjustment.md`. `README.md` lists which entry is where. The
//! conventions are those of `docs/dev/CONVENTIONS.md`: residuals are adjusted minus observed, the
//! reference variance is 1, units are metres, radians and seconds.
//!
//! An adjustment takes any observation equation through the trait [`Equations`]:
//!
//! ```
//! use landsurvey_adjust::{Adjustment, LinearEquations, ObservationCovariance, Unknown, VarianceFactor};
//! use landsurvey_core::SiUnit;
//!
//! // Two height differences from a mark of 100 m, and one between the new points.
//! let unknowns = [Unknown::new("P", SiUnit::Metre, 101.0), Unknown::new("Q", SiUnit::Metre, 102.0)];
//! let mut levels = LinearEquations::new(2);
//! levels.push(&[(0, 1.0)], 100.0 + 1.002, SiUnit::Metre)?;
//! levels.push(&[(1, 1.0)], 100.0 + 2.001, SiUnit::Metre)?;
//! levels.push(&[(0, -1.0), (1, 1.0)], 1.002, SiUnit::Metre)?;
//! let covariance = ObservationCovariance::from_sigmas(&[0.001; 3])?;
//! let solution = Adjustment::new(&unknowns, &levels, &covariance).solve()?;
//! assert!((solution.values()[0] - 101.001).abs() < 1e-9);
//! assert_eq!(solution.redundancy(), 1);
//! assert!(solution.sigma(0, VarianceFactor::APriori)? < 0.001);
//! # Ok::<(), landsurvey_adjust::Error>(())
//! ```

pub mod blocking;
pub mod datum;
pub mod defects;
pub mod derived;
pub mod distributions;
pub mod equations;
pub mod error;
pub mod levels;
pub mod linalg;
pub mod mixed;
pub mod normal;
pub mod parametric;
pub mod plane;
pub mod precision;
pub mod propagation;
pub mod resection;
pub mod robust;
pub mod sequential;
pub mod snooping;
pub mod solve;
pub mod space;
pub mod standards;
pub mod testing;
pub mod total;
pub mod transform;
pub mod traverse;
pub mod variance_components;
pub mod weighting;
pub mod weights;

pub use blocking::{JunctionSolution, ReducedBlock, solve_junctions};
pub use datum::{
    ConditionTest, DatumChange, DatumConditions, FreeNetwork, Motions, compare_control, solve_free_network,
    test_conditions,
};
pub use defects::{DefectReport, find_defects};
pub use distributions::Reference;
pub use equations::{Equations, LinearEquations, StopRule, Unknown};
pub use error::{Error, Result};
pub use levels::LevelNet;
pub use linalg::{Cholesky, Matrix, NormalEquations, NormalFactor, PatternInverse, SparseRows};
pub use mixed::{
    Conditions, LinearConditions, MixedEquations, MixedSolution, adjust_conditions, adjust_mixed,
};
pub use parametric::{Adjustment, Checks, Damping, Options, Solution};
pub use plane::{Coordinate, PlaneNet};
pub use sequential::{Estimate, ObservationSet};
pub use solve::{Method, QrSolution, SvdSolution};
pub use space::SpaceNet;
pub use total::{Line, TotalLeastSquares, fit_line, total_least_squares, total_least_squares_weighted};
pub use weights::{ObservationCovariance, VarianceFactor};
