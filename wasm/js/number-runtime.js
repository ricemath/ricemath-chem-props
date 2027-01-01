/** @typedef {import('./number-forms.js').Ratio} Ratio */
/** @typedef {{add: typeof add, sub: typeof sub, mul: typeof mul, div: typeof div}} Operations */
/** @typedef {[string, string[], boolean, boolean, string[], null | ((x: Ratio[], ops: Operations) => Ratio)]} FormSpec */

/** Reduce a fraction, keeping its denominator positive. @param {bigint} num @param {bigint} den */
function reduce(num, den) {
  if (den < 0n) { num = -num; den = -den; }
  let a = num < 0n ? -num : num;
  let b = den;
  while (b) { const rest = a % b; a = b; b = rest; }
  return Object.freeze({ num: num / a, den: den / a });
}
/** @param {Ratio} a @param {Ratio} b */
function add(a, b) { return reduce(a.num * b.den + b.num * a.den, a.den * b.den); }
/** @param {Ratio} a @param {Ratio} b */
function sub(a, b) { return reduce(a.num * b.den - b.num * a.den, a.den * b.den); }
/** @param {Ratio} a @param {Ratio} b */
function mul(a, b) { return reduce(a.num * b.num, a.den * b.den); }
/** @param {Ratio} a @param {Ratio} b */
function div(a, b) { return reduce(a.num * b.den, a.den * b.num); }

/** Round a signed i64 fraction once, with ties to even. The exponent stays within [-63, 63].
 * @param {Ratio} r @returns {number}
 */
function toNumber(r) {
  if (r.num === 0n) return 0;
  const negative = r.num < 0n;
  const num = negative ? -r.num : r.num;
  let exponent = num.toString(2).length - r.den.toString(2).length;
  if (exponent >= 0 ? num < (r.den << BigInt(exponent))
    : (num << BigInt(-exponent)) < r.den) exponent--;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? num << BigInt(shift) : num;
  const denominator = shift >= 0 ? r.den : r.den << BigInt(-shift);
  let significand = numerator / denominator;
  const twiceRemainder = 2n * (numerator % denominator);
  if (twiceRemainder > denominator
    || (twiceRemainder === denominator && significand % 2n !== 0n)) significand++;
  const result = Number(significand) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/** Install generated forms without changing the plain function implementations.
 * @param {FormSpec[]} forms @param {Record<string, Function>} wide
 * @param {Record<string, Function>} single
 * @param {(input: string, reason: string) => never} fail
 */
export function installForms(forms, wide, single, fail) {
  const minimum = -(1n << 63n), maximum = (1n << 63n) - 1n;
  /** @param {unknown} v @param {string} name @returns {Ratio} */
  const ratioOf = (v, name) => {
    const r = typeof v === 'bigint' ? { num: v, den: 1n }
      : /** @type {Ratio | null | undefined} */ (v);
    if (!r || typeof r.num !== 'bigint' || typeof r.den !== 'bigint') {
      return fail(name, 'expected a bigint or { num, den } with bigint parts');
    }
    if (r.num < minimum || r.num > maximum || r.den < minimum || r.den > maximum) {
      return fail(name, 'integer must fit in signed 64 bits');
    }
    if (r.den === 0n) return fail(name, 'denominator must not be zero');
    return reduce(r.num, r.den);
  };
  /** @param {unknown} v @param {string} name */
  const roundedRatio = (v, name) => {
    // A bare integer must survive conversion exactly; explicit fractions round once to f64.
    const r = ratioOf(v, name);
    const result = toNumber(r);
    if (typeof v === 'bigint' && BigInt(result) !== v) {
      return fail(name, 'integer is not exactly representable as a number');
    }
    return result;
  };
  /** @param {unknown} v @param {string} name */
  const roundedSingle = (v, name) => {
    if (typeof v !== 'number') return fail(name, 'expected a number');
    return Math.fround(v);
  };
  for (const [member, kinds, hasSingle, hasRatio, names, exact] of forms) {
    const plain = wide[member];
    const narrow = single[member];
    /** @param {unknown[]} values @param {(v: unknown, name: string) => unknown} convert */
    const converted = (values, convert) => {
      if (values.length !== kinds.length) return fail('', 'argument count');
      return values.map((v, i) => {
        const name = names[i] ?? '';
        if (kinds[i] === 'list') {
          if (!Array.isArray(v)) return fail(name, 'expected an array');
          return v.map((item) => convert(item, name));
        }
        if (kinds[i] === 'record') {
          const r = /** @type {import('./chem-props.js').RecordResult} */ (v);
          return { ...r, tmin: convert(r.tmin, name), tmax: convert(r.tmax, name),
            coefficients: r.coefficients.map((item) => convert(item, name)) };
        }
        return convert(v, name);
      });
    };
    if (hasSingle) {
      /** @param {...unknown} values */
      const fn = (...values) => Math.fround(narrow(...converted(values, roundedSingle)));
      wide[`${member}F32`] = fn;
      single[`${member}F32`] = fn;
    }
    if (hasRatio) {
      /** @param {...unknown} values */
      const fn = (...values) => {
        if (!exact) return plain(...converted(values, roundedRatio));
        const ratios = /** @type {Ratio[]} */ (converted(values, ratioOf));
        // Validate the plain model's input domain before exact arithmetic. All i64 ratios are
        // finite normal f64 values, and their signs are preserved by this conversion.
        plain(...ratios.map((r) => toNumber(r)));
        return exact(ratios, { add, sub, mul, div });
      };
      wide[`${member}Ratio`] = fn;
      single[`${member}Ratio`] = fn;
    }
  }
}
