//! Commands of the adjustment crate: `network adjust`, `covariance propagate` and `line fit`
//! (`docs/research/math/03-adjustment.md`, B.1, B.4, B.5, A.4, B.7).

use landsurvey_adjust::propagation::propagate_matrix;
use landsurvey_adjust::{
    Adjustment, Error, LinearEquations, Matrix, Method, ObservationCovariance, Options, Unknown,
    VarianceFactor, fit_line,
};
use landsurvey_core::SiUnit;
use serde_json::{Value, json};

use crate::Outcome;
use crate::request::{Failure, Request};

const UNITS: [(&str, SiUnit); 4] =
    [("metre", SiUnit::Metre), ("radian", SiUnit::Radian), ("second", SiUnit::Second), ("one", SiUnit::One)];

const METHODS: [(&str, Method); 3] =
    [("cholesky", Method::Cholesky), ("qr", Method::Qr), ("svd", Method::Svd)];

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::new(error.name(), error.to_string(), error.next_step())
    }
}

pub fn adjust_fields() -> Value {
    let units: Vec<&str> = UNITS.iter().map(|(name, _)| *name).collect();
    let methods: Vec<&str> = METHODS.iter().map(|(name, _)| *name).collect();
    json!({
        "unknowns": {
            "is": "list of objects",
            "name": "text, each name once",
            "unit": units,
            "approximate": "number; where the iteration starts",
        },
        "observations": {
            "is": "list of objects: the sum of coefficient times unknown was observed as `value`",
            "terms": "object of unknown name and coefficient; what is known, such as a held height, belongs into `value`",
            "value": "number",
            "sigma": "standard deviation, one sigma, in the unit of `value`",
            "unit": "the unit of `value`; needed only when the unknowns in `terms` have different units",
        },
        "priors": "optional, written as `observations`: values known beforehand with their sigma",
        "constraints": "optional, written as `observations` without `sigma`: relations that hold exactly",
        "method": {"optional": methods, "default": "cholesky"},
    })
}

pub fn propagate_fields() -> Value {
    json!({
        "jacobian": "matrix: a row for each result, the derivatives of it by each input",
        "covariance": "matrix: the covariance of the inputs at one sigma; an input without error has a row and a column of zeros",
    })
}

pub fn line_fit_fields() -> Value {
    json!({
        "computes": "y = intercept + slope * x for measured pairs of numbers with equal errors in x and y; not a line between points in coordinates, and not for a line parallel to the y axis",
        "x": "list of numbers",
        "y": "list of numbers, as many as `x`; all x and y have the same standard deviation",
    })
}

fn unknowns(request: &mut Request) -> Result<Vec<Unknown>, Failure> {
    let mut result: Vec<Unknown> = Vec::new();
    for mut item in request.objects("unknowns")? {
        let place = item.place("name");
        let name = item.text("name")?;
        if result.iter().any(|known| known.name == name) {
            return Err(Failure::new(
                "repeated-name",
                format!("{place}: \"{name}\" is the name of an earlier unknown"),
                "Give every unknown a name of its own.",
            ));
        }
        let unit = item.choice("unit", &UNITS)?;
        result.push(Unknown::new(name, unit, item.number("approximate")?));
        item.finish()?;
    }
    Ok(result)
}

/// Reads equations; those without `with_sigma` hold exactly.
fn equations(
    items: Vec<Request>,
    unknowns: &[Unknown],
    with_sigma: bool,
) -> Result<(LinearEquations, ObservationCovariance), Failure> {
    let mut result = LinearEquations::new(unknowns.len());
    let mut covariance = ObservationCovariance::new();
    for mut item in items {
        let terms_place = item.place("terms");
        let mut terms = Vec::new();
        let mut units = Vec::new();
        for (name, coefficient) in item.named_numbers("terms")? {
            let Some(place) = unknowns.iter().position(|unknown| unknown.name == name) else {
                return Err(Failure::new(
                    "unknown-name",
                    format!("{terms_place}: no unknown has the name \"{name}\""),
                    "Use the names given in `unknowns`; a known quantity belongs into `value`.",
                ));
            };
            terms.push((place, coefficient));
            units.push(unknowns[place].unit);
        }
        let unit = match (item.optional_choice("unit", &UNITS)?, units.first()) {
            (Some(unit), _) => unit,
            (None, Some(first)) if units.iter().all(|unit| unit == first) => *first,
            _ => {
                return Err(Failure::new(
                    "missing-field",
                    format!("the field \"{}\" is missing", item.place("unit")),
                    "Name the unit of `value`: the terms do not have one common unit.",
                ));
            }
        };
        let value = item.number("value")?;
        result.push(&terms, value, unit).map_err(|error| Failure::from(error).at(&terms_place))?;
        if with_sigma {
            let place = item.place("sigma");
            covariance.push_sigma(item.number("sigma")?).map_err(|error| Failure::from(error).at(&place))?;
        }
        item.finish()?;
    }
    Ok((result, covariance))
}

pub fn adjust(mut request: Request) -> Outcome {
    let unknowns = unknowns(&mut request)?;
    let (observations, covariance) = equations(request.objects("observations")?, &unknowns, true)?;
    let priors = request.optional_objects("priors")?.unwrap_or_default();
    let (priors, prior_covariance) = equations(priors, &unknowns, true)?;
    let constraints = request.optional_objects("constraints")?.unwrap_or_default();
    let (constraints, _) = equations(constraints, &unknowns, false)?;
    let method = request.optional_choice("method", &METHODS)?.unwrap_or(Method::Cholesky);
    request.finish()?;

    let solution = Adjustment::new(&unknowns, &observations, &covariance)
        .with_prior(&priors, &prior_covariance)
        .with_constraints(&constraints)
        .with_options(Options { method, ..Options::default() })
        .solve()?;
    let mut adjusted = Vec::new();
    for (i, (unknown, value)) in unknowns.iter().zip(solution.values()).enumerate() {
        let sigma = solution.sigma(i, VarianceFactor::APriori)?;
        adjusted.push(json!({"name": unknown.name, "value": value, "sigma": sigma}));
    }
    let numbers = solution.redundancy_numbers()?;
    let (observed, prior) = numbers.split_at(solution.residuals().len().min(numbers.len()));
    let result = json!({
        "unknowns": adjusted,
        "residuals": solution.residuals(),
        "redundancy_numbers": observed,
        "prior_residuals": solution.prior_residuals(),
        "prior_redundancy_numbers": prior,
        "omega": solution.omega(),
        "redundancy": solution.redundancy(),
        "variance_factor": solution.variance_factor(),
        "constraint_increment": solution.constraint_increment(),
        "rank_defect": solution.rank_defect(),
        "condition": solution.condition(),
    });
    let mut warnings = vec!["Sigmas are a priori: not scaled with the variance factor.".to_owned()];
    if solution.redundancy() == 0 {
        warnings.push("There is no redundancy: nothing checks the observations.".to_owned());
    }
    if solution.rank_defect() > 0 {
        warnings.push(
            "The observations do not determine all unknowns: this is the solution with the smallest corrections."
                .to_owned(),
        );
    }
    Ok((result, warnings))
}

fn matrix(request: &mut Request, name: &str) -> Result<Matrix, Failure> {
    let read = request.matrix(name)?;
    Matrix::from_rows(read.rows, read.columns, &read.values)
        .map_err(|error| Failure::from(error).at(&request.place(name)))
}

/// Refuses a matrix that is no covariance. Inputs without error, whose row and column are zero, pass.
fn check_covariance(covariance: &Matrix) -> Result<(), Error> {
    if covariance.rows() == covariance.columns() {
        let size = covariance.rows();
        let zero = |i: usize| (0..size).all(|j| covariance[(i, j)] == 0.0 && covariance[(j, i)] == 0.0);
        let kept: Vec<usize> = (0..size).filter(|i| !zero(*i)).collect();
        let values: Vec<f64> =
            kept.iter().flat_map(|i| kept.iter().map(move |j| covariance[(*i, *j)])).collect();
        if !kept.is_empty() {
            let part = Matrix::from_rows(kept.len(), kept.len(), &values)?;
            ObservationCovariance::new().push_matrix(part)?;
        }
    }
    Ok(())
}

pub fn propagate(mut request: Request) -> Outcome {
    let jacobian = matrix(&mut request, "jacobian")?;
    let covariance = matrix(&mut request, "covariance")?;
    let place = request.place("covariance");
    request.finish()?;
    check_covariance(&covariance).map_err(|error| Failure::from(error).at(&place))?;
    let result = propagate_matrix(&jacobian, &covariance)?;
    let rows: Vec<&[f64]> = (0..result.rows()).map(|i| result.row(i)).collect();
    Ok((json!({"covariance": rows}), Vec::new()))
}

pub fn line_fit(mut request: Request) -> Outcome {
    let x = request.numbers("x")?;
    let y = request.numbers("y")?;
    request.finish()?;
    let line = fit_line(&x, &y)?;
    Ok((json!({"intercept": line.intercept, "slope": line.slope, "omega": line.omega}), Vec::new()))
}
