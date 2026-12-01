//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

mod common;

use std::collections::HashMap;

use common::{Case, conv};
use ricemath_chem_props::vapor::{antoine_pressure, wagner_pressure};
use ricemath_chem_props::{Error, Float};

fn wagner_call<T: Float>(c: &Case, t: T, scale: f64) -> Result<Vec<T>, Error> {
    let k = conv::<T>(&c.get("coef"));
    let [tc, pc] = ["tc", "pc"].map(|n| conv::<T>(&c.get(n))[0]);
    let p = wagner_pressure(&[k[0], k[1], k[2], k[3]], tc, pc, t)?;
    Ok(vec![T::from_f64(p.to_f64() * scale)])
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("wagner_pressure", |c, t, _x| wagner_call(c, t, 1.0 + 1e-12));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("wagner_pressure", |c, t, _x| wagner_call(c, t, 1.0 + 1e-5));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("wagner_pressure", |c, t, _x| {
        wagner_call(c, t, 1.0).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "other",
                reason: "test",
            },
            other => other,
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_an_error_is_due() {
    common::replay::<f64, _>("antoine_pressure", |_c, _t, _x| {
        Ok(vec![antoine_pressure(4.5, 1500.0, -60.0, 300.0)?])
    });
}

/// The oracle of one fixture file: the outputs or the error of each row, by the key, the case
/// and the bits of `t` and `x`.
struct Oracle {
    map: HashMap<RowKey, Result<Vec<f64>, String>>,
}

/// The key of a call: the function, the case, the bits of `t` and of `x`.
type RowKey = (String, usize, u64, Vec<u64>);

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let mut map: HashMap<_, Result<Vec<f64>, String>> = HashMap::new();
        for r in common::rows::<T>() {
            let key = (r.key.clone(), r.case, r.t.to_bits(), bits(&r.x));
            match (&r.error, r.i) {
                (Some(e), _) => {
                    map.insert(key, Err(e.clone()));
                }
                (None, Some(i)) => {
                    let entry = map.entry(key).or_insert_with(|| Ok(Vec::new()));
                    if let Ok(v) = entry {
                        if v.len() <= i {
                            v.resize(i + 1, f64::NAN);
                        }
                        v[i] = r.o;
                    }
                }
                (None, None) => panic!("{r:?}"),
            }
        }
        Self { map }
    }

    fn get<T: Float>(&self, key: &str, c: usize, t: T, x: &[T]) -> Result<Vec<T>, Error> {
        let xs: Vec<f64> = x.iter().map(|v| v.to_f64()).collect();
        let k = (key.to_string(), c, t.to_f64().to_bits(), bits(&xs));
        match self.map.get(&k) {
            Some(Ok(v)) => Ok(conv::<T>(v)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(n) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|m| **m == n).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{key}: no row for case {c} t {t:?} x {xs:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 35] = [
    "a",
    "atoms",
    "b",
    "c",
    "cid",
    "coef",
    "coefficients",
    "counts",
    "cv",
    "eps_k",
    "eta",
    "fields",
    "form",
    "h_ref",
    "inchikey",
    "mw",
    "n",
    "name",
    "omega",
    "p",
    "pc",
    "psat",
    "sigma",
    "sum",
    "sums",
    "t",
    "t_ref",
    "tb",
    "tc",
    "tmax",
    "tmin",
    "v_ref",
    "v_star",
    "values",
    "zra",
];

fn helper_accepts_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut keys: Vec<String> = common::rows::<T>().into_iter().map(|r| r.key).collect();
    keys.sort();
    keys.dedup();
    let mut total = (0, 0);
    for key in &keys {
        let (rows, errors) =
            common::replay::<T, _>(key, |c, t, x| oracle.get::<T>(key, c.id(), t, x)).counts();
        total = (total.0 + rows, total.1 + errors);
    }
    assert_eq!(keys.len(), 59);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), TOTAL_F64);
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), TOTAL_F32);
}

const TOTAL_F64: (usize, usize) = (1114, 546);
const TOTAL_F32: (usize, usize) = (1114, 556);
