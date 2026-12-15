//! The libm bit table of the Ada port (`ada/tests/data/libm_bits.tsv`) equals the bits of the
//! `libm` crate. To write the table again, make its content the word `placeholder`.

use std::fmt::Write;

fn table() -> String {
    let mut s =
        String::from("# libm 0.2.16 bits: function, argument bits, n, result bits (hex)\nfn\tx\tn\ty\n");
    let mut xs: Vec<f64> = vec![
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        709.78,
        709.79,
        -708.4,
        -745.2,
        -745.0,
        1e-10,
        -1e-10,
        0.3,
        -0.3,
        0.5,
        1.0,
        -1.0,
        1.0e300,
        f64::MIN_POSITIVE,
        5e-324,
    ];
    for k in -400..400 {
        xs.push(f64::from(k) * 1.7371 + 0.123_456_789);
    }
    for k in 0..200 {
        xs.push(f64::from(k) * 0.011 - 1.1);
    }
    for &x in &xs {
        let y = libm::exp(x).to_bits();
        writeln!(s, "exp\t{:016x}\t0\t{y:016x}", x.to_bits()).unwrap();
    }
    for x in [1.0, -3.5, 5e-324, f64::MAX, 0.1, f64::MIN_POSITIVE] {
        for n in [
            -3000, -2200, -1100, -1074, -1023, -1022, -60, -1, 0, 1, 52, 1023, 1024, 2000, 3000,
        ] {
            let y = libm::scalbn(x, n).to_bits();
            writeln!(s, "scalbn\t{:016x}\t{n}\t{y:016x}", x.to_bits()).unwrap();
        }
    }
    s
}

#[test]
fn ada_libm_bit_table_equals_libm() {
    // Given the libm crate, when the table is computed, then it equals the committed table.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/ada/tests/data/libm_bits.tsv");
    if std::fs::read_to_string(path).unwrap().starts_with("placeholder") {
        std::fs::write(path, table()).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), table());
}
