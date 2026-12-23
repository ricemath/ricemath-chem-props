# ricemath-chem-props

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library works out the properties of one [pure chemical substance](https://en.wikipedia.org/wiki/Chemical_substance), such as the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) of a liquid or the heat that it takes to warm it.
It holds no data: you bring the numbers for your chemical, and the library does the maths.

**What you can do with it:**

- Find the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) of a liquid at a temperature, with [`antoine_pressure`](#antoine_pressure), [`wagner_pressure`](#wagner_pressure) or [`lee_kesler_pressure`](#lee_kesler_pressure). Find the temperature for a given pressure with [`antoine_temperature`](#antoine_temperature).
- Find the [molar volume](https://en.wikipedia.org/wiki/Molar_volume) of a liquid with [`rackett_volume`](#rackett_volume) or [`costald_volume`](#costald_volume), and the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) with [`watson_enthalpy`](#watson_enthalpy) or [`pitzer_enthalpy`](#pitzer_enthalpy).
- Work out a property from a fitted <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> equation with [`dippr_100`](#dippr_100) to [`dippr_107`](#dippr_107), and find the temperature for a given value with [`dippr_101_temperature`](#dippr_101_temperature) and its relatives.
- Work out the [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity), [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) and [entropy](https://en.wikipedia.org/wiki/Entropy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) from <abbr title="Equations of 7 or 9 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas.">NASA polynomials</abbr> or <abbr title="An equation of 8 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas. Its variable is the temperature divided by 1000.">Shomate equation</abbr> numbers with [`nasa7_cp_r`](#nasa7_cp_r), [`nasa9_cp_r`](#nasa9_cp_r) or [`shomate_cp`](#shomate_cp).
- Estimate the [viscosity](https://en.wikipedia.org/wiki/Viscosity) and the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of a fluid with [`chapman_enskog_viscosity`](#chapman_enskog_viscosity) and [`eucken_conductivity`](#eucken_conductivity).
- Estimate the constants of the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29), a [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point) or a [melting point](https://en.wikipedia.org/wiki/Melting_point) from the parts of a molecule: add the group values with [`group_sum`](#group_sum), then call [`joback_tb`](#joback_tb), [`lydersen_tc`](#lydersen_tc) or [`cg_tc`](#cg_tc).
- Average the critical constants of a mixture with [`kay_tc`](#kay_tc-kay_pc-kay_omega).
- Read your own data file with [`parse_record`](#parse_record) and [`record_eval`](#record_eval), and run a polynomial for many temperatures in one call with [`dippr_100_batch`](#dippr_100_batch).

**Who uses it:**

- A process engineer sizes a pump, a boiler or a [distillation](https://en.wikipedia.org/wiki/Distillation) column. These need the properties of the fluid at the working temperature.
- A student checks a hand calculation of a vapor pressure or a heat of vaporization.
- A safety engineer checks how much vapor a liquid gives off at the temperature of a storage tank.
- A software developer builds a simulation or a data tool. The crate allocates nothing and can run without the standard library, so it fits small programs and the language bindings.

**Main topics:**

- [Vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure): how hard the vapor of a liquid pushes at one temperature. Equations: [Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation), <abbr title="An equation that fits vapor pressure from low temperature up to the critical point. It uses four fitted numbers.">Wagner equation</abbr>.
- [Critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29) and [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor): two ways to describe a chemical, used by the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states) to compare chemicals.
- [Molar volume](https://en.wikipedia.org/wiki/Molar_volume): the volume of one mole of a liquid. Methods: <abbr title="An equation for the volume of a saturated liquid. It uses the critical point and one fitted factor.">Rackett equation</abbr>, <abbr title="A method for the volume of a saturated liquid that uses a characteristic volume and the acentric factor.">COSTALD</abbr>.
- [Enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization): the heat that turns a liquid into gas.
- [Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity), [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) and [entropy](https://en.wikipedia.org/wiki/Entropy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas): fitted with <abbr title="Equations of 7 or 9 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas.">NASA polynomials</abbr> and the <abbr title="An equation of 8 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas. Its variable is the temperature divided by 1000.">Shomate equation</abbr>.
- [Curve fitting](https://en.wikipedia.org/wiki/Curve_fitting) with <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> equation forms: numbered equations that fit one property against temperature.
- [Viscosity](https://en.wikipedia.org/wiki/Viscosity) and [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity): how a fluid resists flow and how it carries heat.
- [Group-contribution methods](https://en.wikipedia.org/wiki/Group-contribution_method): estimates from the parts of a molecule, such as the [Joback method](https://en.wikipedia.org/wiki/Joback_method).
- [Mole fractions](https://en.wikipedia.org/wiki/Mole_fraction) and combining rules: how to describe a mixture of chemicals.
- [Bisection method](https://en.wikipedia.org/wiki/Bisection_method): how the inverse functions find a temperature.
- [InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier) and [PubChem](https://en.wikipedia.org/wiki/PubChem): standard names for a chemical, used to label your data.

**A small example.** The Antoine numbers below are test numbers, not the data of a real chemical. The fit is `log10(p) = 4.5 - 1500 / (t - 60)`. At 360 K the term `t + c` is 300, so `log10(p)` is `4.5 - 5 = -0.5`.

```rust
use ricemath_chem_props::antoine_pressure;
let p = antoine_pressure(4.5_f64, 1500.0, -60.0, 360.0).unwrap();
// p is 0.3162..., which is 10^-0.5 (the library test checks it to 1e-15)
```

The library has the same functions in many languages, and the answers are the same.

## Words to know

- **Pure compound:** one [chemical substance](https://en.wikipedia.org/wiki/Chemical_substance), not a mixture.
- **Correlation:** a short equation that fits measured data. You put in numbers, and you get a property.
- **Coefficients:** the fixed numbers of a correlation. You get them from your own source. The library has none.
- **[Vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure):** the pressure of the gas that is in balance with the liquid at a given temperature.
- **[Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation):** a three-number correlation for vapor pressure.
- **<abbr title="An equation that fits vapor pressure from low temperature up to the critical point. It uses four fitted numbers.">Wagner equation</abbr>:** a four-number correlation for vapor pressure. It needs the critical point.
- **[Critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29):** the highest temperature and pressure at which a liquid and its gas can both exist. `tc` is its temperature in K. `pc` is its pressure in Pa.
- **[Normal boiling point](https://en.wikipedia.org/wiki/Boiling_point):** the temperature at which the liquid boils at 101325 Pa. `tb` is this temperature in K.
- **[Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor) (`omega`):** a number that tells how far a molecule is from a simple round shape. It has no unit.
- **[Law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states):** the idea that fluids behave alike when you compare each one with its own critical point.
- **<abbr title="The temperature divided by tc. It has no unit.">Reduced temperature</abbr>:** the temperature divided by `tc`. It has no unit.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** the heat content of a substance. A change of enthalpy is the heat that you add at constant pressure.
- **[Enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization):** the heat that turns one mole of liquid into gas at one temperature.
- **[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) (`cp`):** the heat that warms one mole of a substance by 1 K.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how spread out the energy of a substance is.
- **[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas):** a gas at low pressure, where the molecules do not affect each other.
- **[Mole](https://en.wikipedia.org/wiki/Mole_%28unit%29):** a fixed, very large number of molecules. A mole is the unit of amount.
- **[Molar mass](https://en.wikipedia.org/wiki/Molar_mass) (`mw`):** the mass of one mole, in g/mol.
- **[Molar volume](https://en.wikipedia.org/wiki/Molar_volume):** the volume of one mole, in m³/mol.
- **[Mole fraction](https://en.wikipedia.org/wiki/Mole_fraction):** the share of one component in a mixture, counted in moles. The shares add up to 1.
- **[Gas constant](https://en.wikipedia.org/wiki/Gas_constant) (`R`):** the constant that links energy, temperature and amount of gas. The library holds it as `GAS_CONSTANT`, in J/(mol K).
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity):** how much a fluid resists flow, in Pa s. Honey has a high viscosity.
- **[Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity):** how well a substance carries heat, in W/(m K).
- **[Lennard-Jones potential](https://en.wikipedia.org/wiki/Lennard-Jones_potential):** a model of the force between two molecules. It has a size `sigma` and an energy `eps_k`.
- **<abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> forms:** a set of numbered equations (100 to 107) that fit properties against temperature.
- **<abbr title="Equations of 7 or 9 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas.">NASA polynomials</abbr>:** equations of 7 or 9 numbers for heat capacity, enthalpy and entropy of an ideal gas.
- **<abbr title="An equation of 8 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas. Its variable is the temperature divided by 1000.">Shomate equation</abbr>:** an equation of 8 numbers for the same ideal-gas properties.
- **[Group contribution](https://en.wikipedia.org/wiki/Group-contribution_method):** a way to estimate a property from the parts (groups of atoms) of a molecule. Each part adds a fixed amount.
- **Group sum:** the total of the counts of the groups times their amounts.
- **[Joback](https://en.wikipedia.org/wiki/Joback_method), Lydersen, Constantinou-Gani:** three group-contribution methods.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** a way to find a root. You halve an interval again and again and keep the half that holds the answer.
- **[Strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function):** a function that rises all the way or falls all the way.
- **Record:** one line of text with the name of a chemical, a property, a form and its coefficients.
- **[InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier):** a 27-character code that names a chemical in a standard way.
- **[PubChem](https://en.wikipedia.org/wiki/PubChem) CID:** the number of a chemical in the PubChem database.
- **Number type:** `f32` or `f64`. The functions compute in `f64` and round the result to your type. This is the [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) format of a computer.
- **Kernel:** the piece of code that runs a batch function. The name is `scalar`, or `avx2` or `neon` with the feature `simd`.

## How the parts fit together

![Map of the function groups: group sums feed group estimates, which give the key numbers tc, pc, tb and omega; the key numbers feed the corresponding-states estimates and the mixture rules; fitted equations feed the loader, the inverse functions and the batch functions.](../images/chem-props-map.svg)

The usual order of calls depends on what you have. Start from the data that you hold.

- **You have fitted numbers of a known form:** call the forward function of the form: [`antoine_pressure`](#antoine_pressure), [`wagner_pressure`](#wagner_pressure), [`dippr_100`](#dippr_100) to [`dippr_107`](#dippr_107), [`nasa7_cp_r`](#nasa7_cp_r), [`nasa9_cp_r`](#nasa9_cp_r) or [`shomate_cp`](#shomate_cp). To find the temperature for a value, call the matching reverse function: [`antoine_temperature`](#antoine_temperature), [`wagner_temperature`](#wagner_temperature) or [`dippr_100_temperature`](#dippr_100_temperature) and its relatives.
- **You keep the numbers in a text file:** call [`parse_record`](#parse_record) on each line, then [`record_eval`](#record_eval) on each record.
- **You need many temperatures:** use [`dippr_100_batch`](#dippr_100_batch), [`nasa7_cp_r_batch`](#nasa7_cp_r_batch) or [`shomate_cp_batch`](#shomate_cp_batch).
- **You know the critical point and the acentric factor:** call a corresponding-states function: [`lee_kesler_pressure`](#lee_kesler_pressure), [`ambrose_walton_pressure`](#ambrose_walton_pressure), [`pitzer_enthalpy`](#pitzer_enthalpy), [`costald_volume`](#costald_volume) or [`letsou_stiel_viscosity`](#letsou_stiel_viscosity). Get `omega` from [`acentric_factor`](#acentric_factor) or [`lee_kesler_acentric`](#lee_kesler_acentric).
- **You know one volume or one heat of vaporization:** move it to a new temperature with [`rackett_volume_ref`](#rackett_volume_ref) or [`watson_enthalpy`](#watson_enthalpy). [`riedel_enthalpy`](#riedel_enthalpy) and [`chen_enthalpy`](#chen_enthalpy) give the heat at the normal boiling point, which you can pass to [`watson_enthalpy`](#watson_enthalpy).
- **You know only the structure of a molecule:** make a sum for each property with [`group_sum`](#group_sum). Call [`joback_tb`](#joback_tb), then [`joback_tc`](#joback_tc), or use [`lydersen_tc`](#lydersen_tc) or [`cg_tc`](#cg_tc). The results `tc`, `pc`, `tb` and `omega` then feed the corresponding-states functions.
- **You have a mixture:** average the critical constants with [`kay_tc`](#kay_tc-kay_pc-kay_omega), [`kay_pc`](#kay_tc-kay_pc-kay_omega) and [`kay_omega`](#kay_tc-kay_pc-kay_omega). Use [`lorentz_sigma`](#lorentz_sigma) and [`berthelot_epsilon`](#berthelot_epsilon) for the size and the energy of an unlike pair.
- **You need a gas conductivity:** get the viscosity with [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), then call [`eucken_conductivity`](#eucken_conductivity) or [`eucken_modified_conductivity`](#eucken_modified_conductivity).

Which function to use instead of which:

- [`lee_kesler_pressure`](#lee_kesler_pressure) or [`ambrose_walton_pressure`](#ambrose_walton_pressure) instead of a fit, when you have no fit. A fit such as [`antoine_pressure`](#antoine_pressure) is better when you have one.
- [`riedel_enthalpy`](#riedel_enthalpy) or [`chen_enthalpy`](#chen_enthalpy) at the boiling point, [`pitzer_enthalpy`](#pitzer_enthalpy) at other temperatures.
- [`eucken_modified_conductivity`](#eucken_modified_conductivity) instead of [`eucken_conductivity`](#eucken_conductivity) for molecules with more than one atom.

A function reports a bad input with an error that names the input. A function that finds no value reports that too. No function changes your data.

## Vapor pressure and boiling

![A curve of vapor pressure against temperature. The curve rises from low temperature to the critical point. A dashed line at 101325 Pa meets the curve at the normal boiling point. Illustration, not to scale.](../images/vapor-pressure-curve.svg)

Temperatures are in K. Pressures are in Pa unless the coefficients use another unit.

### antoine_pressure

**In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.

**More detail:** The [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) is the pressure at which a liquid and its own gas stay in balance at one temperature. The [Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation) says that the base-10 logarithm of this pressure is `a - b / (t + c)`. A small rise in `t` gives a large rise in `p`, so the curve is steep. The equation fits one temperature range of one liquid, and the library does not check that range, so stay inside the range of your source. The units of `a`, `b`, `c`, `t` and `p` come from your source. If your source uses natural logarithms, divide `a` and `b` by `ln 10` first.

**How it fits:** Use [`antoine_temperature`](#antoine_temperature) to go from a pressure back to a temperature. Use [`wagner_pressure`](#wagner_pressure) when you have a Wagner fit, or [`lee_kesler_pressure`](#lee_kesler_pressure) when you know only the critical point and the acentric factor. [`record_eval`](#record_eval) calls this function for a loaded Antoine record.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0).

**Result:** The vapor pressure, in the pressure unit of your numbers.

**It fails when:** An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.

**Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### antoine_temperature

**In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.

**More detail:** This function solves the [Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation) for the temperature: `t = b / (a - log10(p)) - c`. A temperature exists only when `b / (a - log10(p))` is above 0, so the pressure must lie in the range that the fit can reach. When `p` is close to `10^a`, the divisor is close to 0 and the result changes fast. The function gives the temperature in the unit of your numbers. For example, you can use it to find the boiling temperature at a chosen pressure.

**How it fits:** It is the reverse of [`antoine_pressure`](#antoine_pressure) and uses the same three numbers. For a Wagner or DIPPR fit, use [`wagner_temperature`](#wagner_temperature) or [`dippr_101_temperature`](#dippr_101_temperature) instead.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0).

**Result:** The temperature, in the unit of your numbers.

**It fails when:** An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.

**Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### wagner_pressure

**In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.

**More detail:** The <abbr title="An equation that fits vapor pressure from low temperature up to the critical point. It uses four fitted numbers.">Wagner equation</abbr> fits the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) over a long range, from low temperature up to the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29). Let `tau = (tc - t) / tc`. Then `ln(p / pc) = (tc / t) (A tau + B tau^1.5 + C tau^2.5 + D tau^5)`. At `t = tc`, `tau` is 0 and the result is exactly `pc`. The code writes `tau` as `(tc - t) / tc` because this form stays accurate near `tc`. The four numbers `A` to `D` have no unit, and the result has the unit of `pc`.

**How it fits:** Use [`wagner36_pressure`](#wagner36_pressure) when your fit has the powers 3 and 6 and not 2.5 and 5. Never swap the numbers of the two forms. Use [`antoine_pressure`](#antoine_pressure) when you have an Antoine fit, and [`wagner_temperature`](#wagner_temperature) to find the temperature for a given pressure.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### wagner36_pressure

**In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.

**More detail:** This is the <abbr title="An equation that fits vapor pressure from low temperature up to the critical point. It uses four fitted numbers.">Wagner equation</abbr> in its second form. Let `tau = (tc - t) / tc`. Then `ln(p / pc) = (tc / t) (A tau + B tau^1.5 + C tau^3 + D tau^6)`. At `t = tc` the result is `pc`. The numbers `A` to `D` of this form are not the numbers of the 2.5-5 form, so use the set that your source gives for the 3-6 form. The result has the unit of `pc`.

**How it fits:** It is the partner of [`wagner_pressure`](#wagner_pressure). The reverse function is [`wagner36_temperature`](#wagner36_temperature). [`antoine_pressure`](#antoine_pressure) is the choice when your source gives Antoine numbers.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### lee_kesler_pressure

**In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.

**More detail:** This method needs no fitted numbers, because it uses the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states): fluids look alike when you compare them with their [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29). Let `tr = t / tc`. The result is `pc exp(f0(tr) + omega f1(tr))`, where `f0` and `f1` are fixed functions of `tr`. The function `f0` gives a simple fluid, and the [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor) `omega` corrects it for your fluid. Near `tc` the result is close to `pc`. The answer may differ from a measurement, so use a fitted equation when you have one.

**How it fits:** Use [`ambrose_walton_pressure`](#ambrose_walton_pressure) for a second estimate from the same inputs. Get `omega` from [`acentric_factor`](#acentric_factor) or [`lee_kesler_acentric`](#lee_kesler_acentric), and the critical point from [`joback_tc`](#joback_tc) and [`joback_pc`](#joback_pc) when you have no data. [`antoine_pressure`](#antoine_pressure) is better when you have a fit.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### ambrose_walton_pressure

**In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.

**More detail:** This is a second method of the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states) for the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure). Let `tau = (tc - t) / tc` and `tr = t / tc`. Three functions `g0`, `g1` and `g2` are sums of the powers 1, 1.5, 2.5 and 5 of `tau`, divided by `tr`. The result is `pc exp(g0 + omega g1 + omega^2 g2)`. At `t = tc` the result is exactly `pc`. It needs only the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29) and the [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor).

**How it fits:** Use it beside [`lee_kesler_pressure`](#lee_kesler_pressure) to see how far two methods differ for your chemical. Get `omega` from [`acentric_factor`](#acentric_factor) or [`lee_kesler_acentric`](#lee_kesler_acentric).

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Ambrose-Walton corresponding-states equation.

### acentric_factor

**In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.

**More detail:** The [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor) `omega` tells how far the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) curve of a fluid is from the curve of a simple, round molecule. Its definition uses the pressure at 0.7 times the critical temperature: `omega = -log10(psat / pc) - 1`. When `psat / pc` is 0.1, the result is 0. The result can be below 0. Give `pc` and `psat` in the same pressure unit.

**How it fits:** Use [`lee_kesler_acentric`](#lee_kesler_acentric) when you do not know `psat`. The result is the `omega` input of [`lee_kesler_pressure`](#lee_kesler_pressure), [`ambrose_walton_pressure`](#ambrose_walton_pressure), [`pitzer_enthalpy`](#pitzer_enthalpy), [`costald_volume`](#costald_volume) and [`letsou_stiel_viscosity`](#letsou_stiel_viscosity).

**Inputs:** `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `pc` or `psat` is not finite or is 0 or less.

**Method:** The definition, `omega = -log10(psat / pc) - 1`.

### lee_kesler_acentric

**In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.

**More detail:** This function turns the Lee-Kesler pressure equation around. It needs one known point of the vapor pressure curve: the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point), where the pressure is 1 atm, that is 101325 Pa. Let `th = tb / tc`. Then `omega = (ln(101325 / pc) - f0(th)) / f1(th)`, with the same `f0` and `f1` as in [`lee_kesler_pressure`](#lee_kesler_pressure). So `pc` must be in Pa. The result is an [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor), with no unit, and it can be below 0.

**How it fits:** It is the choice when you know `tb` but not the pressure at 0.7 `tc`. If you know that pressure, use [`acentric_factor`](#acentric_factor). You can get `tb` from [`joback_tb`](#joback_tb) or [`cg_tb`](#cg_tb).

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The acentric factor. It has no unit.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.

**Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

## Liquid volume

### rackett_volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.

**More detail:** This function gives the [molar volume](https://en.wikipedia.org/wiki/Molar_volume) of a saturated liquid, which is a liquid in balance with its own vapor. The Spencer-Danner form of the <abbr title="An equation for the volume of a saturated liquid. It uses the critical point and one fitted factor.">Rackett equation</abbr> is `v = (R tc / pc) zra^(1 + w^(2/7))`, with `w = (tc - t) / tc`. Here `R` is the [gas constant](https://en.wikipedia.org/wiki/Gas_constant). For a `zra` below 1, the volume grows as the liquid warms. At `t = tc` the result is `zra R tc / pc`. Use temperatures in K, `pc` in Pa, and read the volume in m³/mol.

**How it fits:** Use [`rackett_volume_ref`](#rackett_volume_ref) when you know the volume at one temperature, and [`costald_volume`](#costald_volume) when you have a characteristic volume. [`dippr_105`](#dippr_105) gives a liquid density from a fitted equation.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`).

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Spencer-Danner form of the Rackett equation.

### rackett_volume_ref

**In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.

**More detail:** This form of the <abbr title="An equation for the volume of a saturated liquid. It uses the critical point and one fitted factor.">Rackett equation</abbr> moves a known volume to a new temperature. Let `w = (tc - t) / tc` and `wr = (tc - t_ref) / tc`. Then `v = v_ref zra^(w^(2/7) - wr^(2/7))`. At `t = t_ref` the exponent is 0, so the result is `v_ref`. It needs no critical pressure, and both temperatures must be at most `tc`. The result is a [molar volume](https://en.wikipedia.org/wiki/Molar_volume) in m³/mol.

**How it fits:** Use [`rackett_volume`](#rackett_volume) when you have no measured volume. [`costald_volume`](#costald_volume) is another way to get a liquid volume.

**Inputs:** `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The molar volume at `t` in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### costald_volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.

**More detail:** <abbr title="A method for the volume of a saturated liquid that uses a characteristic volume and the acentric factor.">COSTALD</abbr> was made by Hankinson and Thomson. It gives the [molar volume](https://en.wikipedia.org/wiki/Molar_volume) of a saturated liquid as `v = v_star v0 (1 - omega vd)`. Here `v0` and `vd` are fixed functions of the reduced temperature `t / tc`. The `omega` of this method is the acentric factor of the SRK equation of state, as the code notes. The method works only for `t / tc` from 0.25 to 0.95. Outside this range the function reports an error.

**How it fits:** It is an alternative to [`rackett_volume`](#rackett_volume) and [`rackett_volume_ref`](#rackett_volume_ref).

**Inputs:** `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95.

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.

**Method:** The COSTALD equation of Hankinson and Thomson.

## Enthalpy of vaporization

### watson_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.

**More detail:** The [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) is the heat that turns one mole of liquid into gas. It gets smaller as the temperature rises, and it is 0 at the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29). The Watson scaling law moves one known value to another temperature: `h = h_ref ((tc - t) / (tc - t_ref))^n`. At `t = t_ref` the result is `h_ref`. At `t = tc` the result is 0. The exponent `n` is your input, and 0.38 is a common value.

**How it fits:** Get `h_ref` from [`riedel_enthalpy`](#riedel_enthalpy) or [`chen_enthalpy`](#chen_enthalpy): they give the value at the normal boiling point, so pass `tb` as `t_ref`. Use [`pitzer_enthalpy`](#pitzer_enthalpy) when you have no known value.

**Inputs:** `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization at `t`, in the unit of `h_ref`.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.

**Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### pitzer_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.

**More detail:** This function estimates the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) from the [law of corresponding states](https://en.wikipedia.org/wiki/Law_of_corresponding_states). With `w = (tc - t) / tc`, it computes `h = R tc (7.08 w^0.354 + 10.95 omega w^0.456)`, where `R` is the [gas constant](https://en.wikipedia.org/wiki/Gas_constant). The first term is for a simple fluid. The second term corrects it with the [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor). At `t = tc` the result is 0. If the result would be below 0, the function reports an error.

**How it fits:** Use [`watson_enthalpy`](#watson_enthalpy) when you know the value at one temperature. [`riedel_enthalpy`](#riedel_enthalpy) and [`chen_enthalpy`](#chen_enthalpy) give the value at the normal boiling point only.

**Inputs:** `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.

**Method:** The Pitzer corresponding-states equation.

### riedel_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.

**More detail:** This function estimates the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) at the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point) only. Let `tbr = tb / tc`. Then `h = 1.093 R tc tbr (ln(pc / 1e5) - 1.013) / (0.930 - tbr)`. The term `pc / 1e5` is the critical pressure in bar, and `R` is the [gas constant](https://en.wikipedia.org/wiki/Gas_constant). The result is in J/mol, and a result below 0 gives an error.

**How it fits:** [`chen_enthalpy`](#chen_enthalpy) does the same job with another equation, so you can compare the two. Pass the result to [`watson_enthalpy`](#watson_enthalpy) to move it to other temperatures.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

**Method:** The Riedel equation.

### chen_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.

**More detail:** This function estimates the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) at the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point) by the Chen equation. Let `tbr = tb / tc`. Then `h = R tc tbr (3.978 tbr - 3.958 + 1.555 ln(pc / 1e5)) / (1.07 - tbr)`. The term `pc / 1e5` is the critical pressure in bar. The result is in J/mol. A result below 0 gives an error.

**How it fits:** Compare it with [`riedel_enthalpy`](#riedel_enthalpy). To get the value at another temperature, pass the result to [`watson_enthalpy`](#watson_enthalpy). You can get `tb` from [`joback_tb`](#joback_tb).

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

**Method:** The Chen equation.

## DIPPR equation forms

In these functions, `c` holds your coefficients in the units of your source. The library has no DIPPR coefficients. `t` is the temperature in K (above 0).

### dippr_100

**In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 100 is a polynomial in the temperature: `A + B t + C t² + D t³ + E t⁴`. A [polynomial](https://en.wikipedia.org/wiki/Polynomial) is easy to compute, but a real fit is good only in the temperature range of your source. The result has the unit of your coefficients. The code evaluates the polynomial in nested form.

**How it fits:** Use [`dippr_100_batch`](#dippr_100_batch) for many temperatures, and [`dippr_100_temperature`](#dippr_100_temperature) to find the temperature for a value. [`record_eval`](#record_eval) calls this function for records of the form `dippr100`.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### dippr_101

**In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 101 is `exp(A + B / t + C ln t + D t^E)`. Because of the exponential, the result is always above 0. This shape suits properties that change by a large factor over a range, such as the [vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) and the [viscosity](https://en.wikipedia.org/wiki/Viscosity) of a liquid. The unit of the result is the unit of your coefficients.

**How it fits:** Use [`dippr_101_temperature`](#dippr_101_temperature) to find the temperature for a given value. For vapor pressure you can also use [`antoine_pressure`](#antoine_pressure) or [`wagner_pressure`](#wagner_pressure), if your source gives those numbers.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients. It is always above 0.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### dippr_102

**In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 102 is `A t^B / (1 + C / t + D / t²)`. It is a common form for the [viscosity](https://en.wikipedia.org/wiki/Viscosity) and the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of a gas. The four numbers and the result use the units of your source. The temperature must be above 0.

**How it fits:** Use [`dippr_102_temperature`](#dippr_102_temperature) for the reverse. For a gas you can also estimate viscosity with [`chapman_enskog_viscosity`](#chapman_enskog_viscosity) when you have no fit.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### dippr_104

**In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 104 is `A + B / t + C / t³ + D / t⁸ + E / t⁹`. It has only inverse powers of the temperature. It fits properties such as the [second virial coefficient](https://en.wikipedia.org/wiki/Virial_expansion) of a gas. The code works out `t³`, `t⁸` and `t⁹` by multiplication.

**How it fits:** Use [`dippr_104_temperature`](#dippr_104_temperature) for the reverse. [`dippr_100`](#dippr_100) is the form with positive powers.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### dippr_105

**In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 105 is `A / B^(1 + (1 - t / C)^D)`. It gives the density of a liquid. The code needs `t` not above `C`. `B` and `C` must be above 0. The result has the unit of your coefficients.

**How it fits:** Use [`dippr_105_temperature`](#dippr_105_temperature) for the reverse. [`rackett_volume`](#rackett_volume) and [`costald_volume`](#costald_volume) give a molar volume, not a density, from the critical point.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.

**Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### dippr_106

**In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 106 is `A (1 - tr)^(B + C tr + D tr² + E tr³)`, with `tr = t / tc`. When the exponent is above 0, the result goes to 0 at the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29). This is the right shape for the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) and for the surface tension. You must pass `tc`, and `t` must not be above it.

**How it fits:** Use [`dippr_106_temperature`](#dippr_106_temperature) for the reverse. [`watson_enthalpy`](#watson_enthalpy) and [`pitzer_enthalpy`](#pitzer_enthalpy) are estimates of the same property when you have no fit.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### dippr_107

**In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.

**More detail:** <abbr title="A set of numbered equation forms, each with its own fitted numbers, that fit one property against temperature.">DIPPR</abbr> form 107, the Aly-Lee form, is `A + B (u / sinh u)² + D (v / cosh v)²`, with `u = C / t` and `v = E / t`. It fits the [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas). The functions [sinh and cosh](https://en.wikipedia.org/wiki/Hyperbolic_functions) are the hyperbolic sine and cosine. When `sinh` or `cosh` overflows, the code uses the limit of the ratio, which is 0. `C` and `E` must be above 0.

**How it fits:** Use [`dippr_107_temperature`](#dippr_107_temperature) for the reverse. [`nasa7_cp_r`](#nasa7_cp_r), [`nasa9_cp_r`](#nasa9_cp_r) and [`shomate_cp`](#shomate_cp) give the same property from other kinds of fit.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

## Ideal-gas heat capacity, enthalpy and entropy

You choose the temperature range of your fit and pass its coefficients. `t` is the temperature in K (above 0).

### nasa7_cp_r

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.

**More detail:** The <abbr title="Equations of 7 or 9 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas.">NASA polynomials</abbr> give the properties of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) as a polynomial in `t`. The 7-number form gives `cp / R = a0 + a1 t + a2 t² + a3 t³ + a4 t⁴`. The result is the [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) at constant pressure, divided by the [gas constant](https://en.wikipedia.org/wiki/Gas_constant), so it has no unit. Multiply by `R` to get J/(mol K). The numbers belong to one temperature range, and you choose the range.

**How it fits:** The same seven numbers give the enthalpy with [`nasa7_h_rt`](#nasa7_h_rt) and the entropy with [`nasa7_s_r`](#nasa7_s_r). [`nasa7_cp_r_batch`](#nasa7_cp_r_batch) runs it for many temperatures. [`nasa9_cp_r`](#nasa9_cp_r) is the 9-number form.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 7-term polynomial for heat capacity.

### nasa7_h_rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.

**More detail:** The result is the [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) divided by `R t`, so it has no unit. The 7-number form gives `h / (R t) = a0 + a1 t / 2 + a2 t² / 3 + a3 t³ / 4 + a4 t⁴ / 5 + a5 / t`. The number `a5` is the constant of the enthalpy fit. The difference of two values of `h` is the heat that a gas stream takes up. Multiply by `R t` to get J/mol.

**How it fits:** It uses the same seven numbers as [`nasa7_cp_r`](#nasa7_cp_r) and [`nasa7_s_r`](#nasa7_s_r). Use [`nasa9_h_rt`](#nasa9_h_rt) for 9 numbers and [`shomate_enthalpy`](#shomate_enthalpy) for Shomate numbers.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 7-term polynomial for enthalpy.

### nasa7_s_r

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.

**More detail:** The result is the [entropy](https://en.wikipedia.org/wiki/Entropy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) divided by the [gas constant](https://en.wikipedia.org/wiki/Gas_constant), so it has no unit. The 7-number form gives `s / R = a0 ln t + a1 t + a2 t² / 2 + a3 t³ / 3 + a4 t⁴ / 4 + a6`. The number `a6` is the constant of the entropy fit. Multiply by `R` to get J/(mol K).

**How it fits:** It uses the same seven numbers as [`nasa7_cp_r`](#nasa7_cp_r) and [`nasa7_h_rt`](#nasa7_h_rt). The 9-number form is [`nasa9_s_r`](#nasa9_s_r), and the Shomate form is [`shomate_entropy`](#shomate_entropy).

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 7-term polynomial for entropy.

### nasa9_cp_r

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**More detail:** This is the 9-number form of the <abbr title="Equations of 7 or 9 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas.">NASA polynomials</abbr>. It gives `cp / R = a0 / t² + a1 / t + a2 + a3 t + a4 t² + a5 t³ + a6 t⁴`. The [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) divided by the [gas constant](https://en.wikipedia.org/wiki/Gas_constant) has no unit. The last two numbers, `a7` and `a8`, do not enter here. They are the constants of the enthalpy fit and the entropy fit.

**How it fits:** [`nasa9_h_rt`](#nasa9_h_rt) and [`nasa9_s_r`](#nasa9_s_r) use the same nine numbers. The 7-number form is [`nasa7_cp_r`](#nasa7_cp_r).

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 9-term polynomial for heat capacity.

### nasa9_h_rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.

**More detail:** This function gives the [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) divided by `R t`: `h / (R t) = -a0 / t² + a1 ln t / t + a2 + a3 t / 2 + a4 t² / 3 + a5 t³ / 4 + a6 t⁴ / 5 + a7 / t`. The number `a7` is the constant of the enthalpy fit. The result has no unit.

**How it fits:** Use it with [`nasa9_cp_r`](#nasa9_cp_r) and [`nasa9_s_r`](#nasa9_s_r), which share the nine numbers. The 7-number form is [`nasa7_h_rt`](#nasa7_h_rt).

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 9-term polynomial for enthalpy.

### nasa9_s_r

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**More detail:** This function gives the [entropy](https://en.wikipedia.org/wiki/Entropy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) divided by the [gas constant](https://en.wikipedia.org/wiki/Gas_constant): `s / R = -a0 / (2 t²) - a1 / t + a2 ln t + a3 t + a4 t² / 2 + a5 t³ / 3 + a6 t⁴ / 4 + a8`. The number `a8` is the constant of the entropy fit. The result has no unit.

**How it fits:** Use it with [`nasa9_cp_r`](#nasa9_cp_r) and [`nasa9_h_rt`](#nasa9_h_rt). The 7-number form is [`nasa7_s_r`](#nasa7_s_r).

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 9-term polynomial for entropy.

### shomate_cp

**In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.

**More detail:** The <abbr title="An equation of 8 fitted numbers for the heat capacity, enthalpy and entropy of an ideal gas. Its variable is the temperature divided by 1000.">Shomate equation</abbr> uses the variable `s = t / 1000`. The [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) is `cp = A + B s + C s² + D s³ + E / s²`, in J/(mol K) for an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas). The numbers `F`, `G` and `H` do not enter here. They are used by the enthalpy and entropy functions. Pass your own eight numbers for one temperature range.

**How it fits:** [`shomate_enthalpy`](#shomate_enthalpy) and [`shomate_entropy`](#shomate_entropy) use the same eight numbers. [`shomate_cp_batch`](#shomate_cp_batch) runs this function for many temperatures. [`nasa7_cp_r`](#nasa7_cp_r) is another source for the same property.

**Inputs:** `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### shomate_enthalpy

**In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.

**More detail:** This function gives the change of [enthalpy](https://en.wikipedia.org/wiki/Enthalpy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) from 298.15 K to `t`, in kJ/mol. With `s = t / 1000`, it is `A s + B s² / 2 + C s³ / 3 + D s⁴ / 4 - E / s + F - H`. The unit is kJ/mol, not J/mol. The numbers `F` and `H` come from your source, with the other six.

**How it fits:** It uses the same eight numbers as [`shomate_cp`](#shomate_cp) and [`shomate_entropy`](#shomate_entropy). [`nasa7_h_rt`](#nasa7_h_rt) gives the enthalpy from NASA numbers, but as a ratio to `R t`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The enthalpy change from 298.15 K, in kJ/mol.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The Shomate equation for enthalpy.

### shomate_entropy

**In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.

**More detail:** This function gives the [entropy](https://en.wikipedia.org/wiki/Entropy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) at `t`, in J/(mol K). With `s = t / 1000`, it is `A ln s + B s + C s² / 2 + D s³ / 3 - E / (2 s²) + G`. The number `G` is the constant of the entropy fit.

**How it fits:** It uses the same eight numbers as [`shomate_cp`](#shomate_cp) and [`shomate_enthalpy`](#shomate_enthalpy). [`nasa7_s_r`](#nasa7_s_r) is the NASA form, as a ratio to `R`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The entropy in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The Shomate equation for entropy.

## Viscosity and thermal conductivity

Molar mass `mw` is in g/mol.

### letsou_stiel_viscosity

**In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.

**More detail:** The [viscosity](https://en.wikipedia.org/wiki/Viscosity) of a liquid is its resistance to flow. This method uses the reduced temperature `tr = t / tc`. It makes two quadratic terms `e0` and `e1` in `tr`, and a scale `xi = 2173.424 tc^(1/6) / (sqrt(mw) pc^(2/3))`. Then `eta = (e0 + omega e1) / xi`. The result is in Pa s. When `e0 + omega e1` is below 0, the temperature is above the range of the method, and the function reports an error.

**How it fits:** Get `omega` from [`acentric_factor`](#acentric_factor). Use [`dippr_101`](#dippr_101) when you have a fitted equation for the viscosity of the liquid. For gas viscosity use [`chapman_enskog_viscosity`](#chapman_enskog_viscosity).

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).

**Method:** The Letsou-Stiel correlation with the reduced temperature.

### chapman_enskog_viscosity

**In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.

**More detail:** The [Chapman-Enskog theory](https://en.wikipedia.org/wiki/Chapman%E2%80%93Enskog_theory) gives the [viscosity](https://en.wikipedia.org/wiki/Viscosity) of a dilute gas from the size and the attraction of its molecules. The two numbers `sigma` and `eps_k` belong to a [Lennard-Jones potential](https://en.wikipedia.org/wiki/Lennard-Jones_potential). The code uses `eta = 2.669e-6 sqrt(mw t) / (sigma² om)`, where `om` is a collision integral. Neufeld gave the fit of `om` as a function of `ts = t / eps_k`. The result is in Pa s.

**How it fits:** Pass the viscosity to [`eucken_conductivity`](#eucken_conductivity) or [`eucken_modified_conductivity`](#eucken_modified_conductivity) to get the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of the gas. For a pair of unlike molecules, use [`lorentz_sigma`](#lorentz_sigma) and [`berthelot_epsilon`](#berthelot_epsilon) to get `sigma` and `eps_k`.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

**Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### sato_riedel_conductivity

**In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.

**More detail:** This function estimates the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of a liquid. Let `w = (tc - t) / tc` and `wb = (tc - tb) / tc`. Then `k = (1.11 / sqrt(mw)) (3 + 20 w^(2/3)) / (3 + 20 wb^(2/3))`. At `t = tb` the result is `1.11 / sqrt(mw)`. The result is in W/(m K).

**How it fits:** Get `tb`, `tc` from your own data, or from [`joback_tb`](#joback_tb) and [`joback_tc`](#joback_tc). For a gas use [`eucken_conductivity`](#eucken_conductivity).

**Inputs:** `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Sato-Riedel correlation.

### eucken_conductivity

**In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.

**More detail:** The Eucken relation links the [thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity) of a dilute gas to its [viscosity](https://en.wikipedia.org/wiki/Viscosity): `k = eta (cv + 2.25 R) / M`. Here `M` is the molar mass in kg/mol, which the code gets from `mw * 1e-3`, and `R` is the [gas constant](https://en.wikipedia.org/wiki/Gas_constant). The heat capacity `cv` is at constant volume. For an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas), `cv` is `cp - R`.

**How it fits:** Get `eta` from [`chapman_enskog_viscosity`](#chapman_enskog_viscosity). [`eucken_modified_conductivity`](#eucken_modified_conductivity) is the closer fit for molecules with more than one atom.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

**Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### eucken_modified_conductivity

**In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.

**More detail:** The modified Eucken relation changes the weights of the two parts of the heat: `k = eta (1.32 cv + 1.77 R) / M`. `M` is the molar mass in kg/mol (`mw * 1e-3`), and `R` is the [gas constant](https://en.wikipedia.org/wiki/Gas_constant). It is a closer fit than [`eucken_conductivity`](#eucken_conductivity) for molecules with more than one atom. The result is in W/(m K).

**How it fits:** Use it in place of [`eucken_conductivity`](#eucken_conductivity). Get `eta` from [`chapman_enskog_viscosity`](#chapman_enskog_viscosity).

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

**Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

## Group contributions

You make each sum with `group_sum`, with the contributions from the paper of the method. The library has no table of groups.

![A molecule is split into groups of atoms. Each count is multiplied by the amount that one group adds. group_sum adds the products, and a method function such as joback_tb turns the sum into a property. Illustration, not to scale.](../images/group-contribution.svg)

### group_sum

**In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.

**More detail:** A [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method) estimates a property from the parts of a molecule. Each kind of group adds a fixed amount. This function adds them up: `sum = counts[0] values[0] + counts[1] values[1] + ...`. It adds in order. The counts may be fractions, but not below 0. The library holds no table of groups, so you type the `values` from the paper of the method you use.

**How it fits:** Call it once for each property. Pass the sum to [`joback_tb`](#joback_tb) and the other `joback_` functions, to the `lydersen_` functions or to the `cg_` functions.

**Inputs:** `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`).

**Result:** The sum of each count times its amount. An empty list gives 0.

**It fails when:** A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.

**Method:** The sum of `counts[k] * values[k]`, added in order.

### joback_tb

**In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) is a [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method). This function estimates the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point) as `198 + sum`, in K. The `sum` comes from [`group_sum`](#group_sum) with the Joback values for this property. A result below 0 gives an error.

**How it fits:** Make `sum` with [`group_sum`](#group_sum). The result is the `tb` input of [`joback_tc`](#joback_tc), [`riedel_enthalpy`](#riedel_enthalpy), [`chen_enthalpy`](#chen_enthalpy), [`lee_kesler_acentric`](#lee_kesler_acentric) and [`sato_riedel_conductivity`](#sato_riedel_conductivity).

**Inputs:** `sum`: the Joback group sum for boiling point (finite).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `198 + sum`.

### joback_tm

**In plain words:** Estimates the melting point of a chemical from the groups in its molecule.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [melting point](https://en.wikipedia.org/wiki/Melting_point) as `122.5 + sum`, in K. The `sum` comes from [`group_sum`](#group_sum) with the Joback values for the melting point. A result below 0 gives an error.

**How it fits:** Make `sum` with [`group_sum`](#group_sum). [`cg_tm`](#cg_tm) is the Constantinou-Gani estimate of the same property.

**Inputs:** `sum`: the Joback group sum for melting point (finite).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `122.5 + sum`.

### joback_tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the critical temperature as `tb / (0.584 + 0.965 sum - sum²)`. It needs the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point), which you can estimate with [`joback_tb`](#joback_tb). The result is the temperature, in K, above which a liquid and its gas cannot both exist. A result below 0 gives an error.

**How it fits:** Call [`joback_tb`](#joback_tb) first, then this function. [`joback_pc`](#joback_pc) gives the critical pressure, and [`joback_vc`](#joback_vc) the critical volume. [`lydersen_tc`](#lydersen_tc) and [`cg_tc`](#cg_tc) are other estimates.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite).

**Result:** The critical temperature in K.

**It fails when:** `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### joback_pc

**In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the critical pressure as `1e5 / (0.113 + 0.0032 atoms - sum)²`, in Pa. `atoms` is the number of atoms in the molecule. The `sum` is the Joback sum for critical pressure. The result is the pressure of the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).

**How it fits:** Use it with [`joback_tc`](#joback_tc). The pair `tc` and `pc` is the input of [`lee_kesler_pressure`](#lee_kesler_pressure) and many other functions. [`lydersen_pc`](#lydersen_pc) and [`cg_pc`](#cg_pc) are other estimates.

**Inputs:** `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.

**Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### joback_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the critical volume, which is the [molar volume](https://en.wikipedia.org/wiki/Molar_volume) at the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29), as `(17.5 + sum) * 1e-6`, in m³/mol. A result below 0 gives an error.

**How it fits:** It goes with [`joback_tc`](#joback_tc) and [`joback_pc`](#joback_pc). [`lydersen_vc`](#lydersen_vc) and [`cg_vc`](#cg_vc) are other estimates.

**Inputs:** `sum`: the Joback group sum for critical volume (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `(17.5 + sum) * 1e-6`.

### joback_hf

**In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [enthalpy of formation](https://en.wikipedia.org/wiki/Standard_enthalpy_of_formation) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas), which is the heat of the reaction that makes one mole of the chemical from its elements. The code computes `(68.29 + sum) * 1e3`, in J/mol. The result is negative when the formation gives out heat.

**How it fits:** It goes with [`joback_gf`](#joback_gf), which gives the Gibbs energy of formation.

**Inputs:** `sum`: the Joback group sum for enthalpy of formation (finite).

**Result:** The enthalpy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

**Method:** Joback: `(68.29 + sum) * 1e3`.

### joback_gf

**In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) of formation of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas). The code computes `(53.88 + sum) * 1e3`, in J/mol. A negative value tells you that the chemical tends to form from its elements. A positive value tells you that it does not.

**How it fits:** It goes with [`joback_hf`](#joback_hf). Both functions give a value for the ideal gas, not for the liquid.

**Inputs:** `sum`: the Joback group sum for Gibbs energy (finite).

**Result:** The Gibbs energy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

**Method:** Joback: `(53.88 + sum) * 1e3`.

### joback_hvap

**In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization) at the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point) as `(15.30 + sum) * 1e3`, in J/mol. A result below 0 gives an error.

**How it fits:** [`riedel_enthalpy`](#riedel_enthalpy) and [`chen_enthalpy`](#chen_enthalpy) give the same property from the critical point. [`watson_enthalpy`](#watson_enthalpy) can move the result to another temperature.

**Inputs:** `sum`: the Joback group sum for enthalpy of vaporization (finite).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `(15.30 + sum) * 1e3`.

### joback_hfus

**In plain words:** Estimates the heat that melts one mole of a solid at its melting point.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [enthalpy of fusion](https://en.wikipedia.org/wiki/Enthalpy_of_fusion), the heat that melts one mole of solid at its [melting point](https://en.wikipedia.org/wiki/Melting_point). The code computes `(-0.88 + sum) * 1e3`, in J/mol.

**How it fits:** It goes with [`joback_tm`](#joback_tm), which gives the melting point.

**Inputs:** `sum`: the Joback group sum for enthalpy of fusion (finite).

**Result:** The enthalpy of fusion in J/mol.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

**Method:** Joback: `(-0.88 + sum) * 1e3`.

### joback_cp

**In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas) as a cubic polynomial in `t`: `a0 + a1 t + a2 t² + a3 t³`. The four numbers come from your four sums `s0` to `s3`, with the constants of the method: `a0 = s0 - 37.93`, `a1 = s1 + 0.210`, `a2 = s2 - 3.91e-4` and `a3 = s3 + 2.06e-7`. The result is in J/(mol K).

**How it fits:** Make each of the four sums with [`group_sum`](#group_sum). [`nasa7_cp_r`](#nasa7_cp_r) and [`shomate_cp`](#shomate_cp) give the same property from a fit.

**Inputs:** `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** Joback: a polynomial of the third degree in the temperature.

### joback_viscosity

**In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.

**More detail:** The [Joback method](https://en.wikipedia.org/wiki/Joback_method) estimates the [viscosity](https://en.wikipedia.org/wiki/Viscosity) of a liquid as `mw exp((s0 - 597.82) / t + s1 - 11.202)`. The two sums `s0` and `s1` come from [`group_sum`](#group_sum). The result is in Pa s. A result below 0 gives an error.

**How it fits:** Make each of the two sums with [`group_sum`](#group_sum). [`letsou_stiel_viscosity`](#letsou_stiel_viscosity) and [`dippr_101`](#dippr_101) are other routes to the viscosity of a liquid.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### lydersen_tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.

**More detail:** The Lydersen method is a [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method). It estimates the critical temperature as `tb / (0.567 + sum - sum²)`, in K. It needs the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point). The `sum` is the Lydersen sum for this property.

**How it fits:** Compare it with [`joback_tc`](#joback_tc) and [`cg_tc`](#cg_tc). Get `tb` from [`joback_tb`](#joback_tb) or from your own data.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical temperature in K.

**It fails when:** An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### lydersen_pc

**In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.

**More detail:** The Lydersen method estimates the critical pressure as `101325 mw / (0.34 + sum)²`, in Pa. It needs the molar mass `mw` in g/mol. The `sum` is the Lydersen sum for this property. The result is the pressure of the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29).

**How it fits:** Compare it with [`joback_pc`](#joback_pc) and [`cg_pc`](#cg_pc). It goes with [`lydersen_tc`](#lydersen_tc).

**Inputs:** `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### lydersen_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**More detail:** The Lydersen method estimates the critical volume, the [molar volume](https://en.wikipedia.org/wiki/Molar_volume) at the [critical point](https://en.wikipedia.org/wiki/Critical_point_%28thermodynamics%29), as `(40 + sum) * 1e-6`, in m³/mol. The `sum` is the Lydersen sum for this property.

**How it fits:** It goes with [`lydersen_tc`](#lydersen_tc) and [`lydersen_pc`](#lydersen_pc). [`joback_vc`](#joback_vc) and [`cg_vc`](#cg_vc) are other estimates.

**Inputs:** `sum`: the Lydersen group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

**Method:** Lydersen: `(40 + sum) * 1e-6`.

### cg_tc

**In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.

**More detail:** The Constantinou-Gani method is a [group-contribution method](https://en.wikipedia.org/wiki/Group-contribution_method). Its `sum` is the first-order sum plus the weighted second-order sum, which you make with [`group_sum`](#group_sum). This function estimates the critical temperature as `181.128 ln(sum)`, in K. The [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) needs `sum` above 0.

**How it fits:** Compare it with [`joback_tc`](#joback_tc) and [`lydersen_tc`](#lydersen_tc). It does not need the boiling point.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The critical temperature in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `181.128 ln(sum)`.

### cg_pc

**In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.

**More detail:** The Constantinou-Gani method estimates the critical pressure as `(1 / (sum + 0.10022)² + 1.3705) * 1e5`, in Pa. The `sum` is the group sum of the method, which you make with [`group_sum`](#group_sum).

**How it fits:** Compare it with [`joback_pc`](#joback_pc) and [`lydersen_pc`](#lydersen_pc). It goes with [`cg_tc`](#cg_tc).

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### cg_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.

**More detail:** The Constantinou-Gani method estimates the critical volume as `(sum - 0.00435) * 1e-3`, in m³/mol. The `sum` is the group sum of the method, which you make with [`group_sum`](#group_sum).

**How it fits:** It goes with [`cg_tc`](#cg_tc) and [`cg_pc`](#cg_pc). [`joback_vc`](#joback_vc) and [`lydersen_vc`](#lydersen_vc) are other estimates.

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### cg_tb

**In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.

**More detail:** The Constantinou-Gani method estimates the [normal boiling point](https://en.wikipedia.org/wiki/Boiling_point) as `204.359 ln(sum)`, in K. The `sum` must be above 0. You make it with [`group_sum`](#group_sum).

**How it fits:** Compare it with [`joback_tb`](#joback_tb). The result is the `tb` input of [`riedel_enthalpy`](#riedel_enthalpy) and other functions.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `204.359 ln(sum)`.

### cg_tm

**In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.

**More detail:** The Constantinou-Gani method estimates the [melting point](https://en.wikipedia.org/wiki/Melting_point) as `102.425 ln(sum)`, in K. The `sum` must be above 0. You make it with [`group_sum`](#group_sum).

**How it fits:** Compare it with [`joback_tm`](#joback_tm). It goes with [`cg_tb`](#cg_tb).

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `102.425 ln(sum)`.

### cg_omega

**In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.

**More detail:** The Constantinou-Gani method, in the form of Constantinou, Gani and O'Connell, estimates the [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor) as `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`. The result has no unit. The `sum` is the group sum of this property, which you make with [`group_sum`](#group_sum).

**How it fits:** Use the result as `omega` in [`lee_kesler_pressure`](#lee_kesler_pressure), [`ambrose_walton_pressure`](#ambrose_walton_pressure) and [`pitzer_enthalpy`](#pitzer_enthalpy). [`acentric_factor`](#acentric_factor) gives it from a measured pressure.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

## Coefficient loader

### parse_record

**In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.

**More detail:** The loader lets you keep your own data in a text file and use it with the library. One line holds `name;inchikey;cid;property;form;tmin;tmax;coefficients`. The [InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier) and the [PubChem](https://en.wikipedia.org/wiki/PubChem) number may be empty. The form says which equation to use: `antoine`, `wagner25`, `wagner36`, `dippr100`, `dippr101`, `dippr102`, `dippr104`, `dippr105`, `dippr106`, `dippr107`, `nasa7` or `shomate`. The number of coefficients must match the form. An empty line or a line that starts with `#` gives nothing, so you can add comments.

**How it fits:** Read your file line by line and call this function on each line. Then call [`record_eval`](#record_eval) on each record. [`Compound::new`](#compoundnew) makes the key inside the record, and [`is_inchikey`](#is_inchikey) checks the InChIKey.

**Inputs:** `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`.

**Result:** A record, or nothing for an empty line or a line that starts with `#`.

**It fails when:** The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.

**Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### record_eval

**In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.

**More detail:** This function takes a record from [`parse_record`](#parse_record) and calls the right equation for its form. The temperature must be inside the range `tmin` to `tmax` of the record. A form that needs the critical point, such as `wagner25` or `dippr106`, finds `tc` and `pc` in the coefficients of the record. The result is in the unit of the coefficients.

**How it fits:** It is the second half of the loader. The forms call [`antoine_pressure`](#antoine_pressure), [`wagner_pressure`](#wagner_pressure), [`wagner36_pressure`](#wagner36_pressure), the DIPPR functions, [`nasa7_cp_r`](#nasa7_cp_r) and [`shomate_cp`](#shomate_cp).

**Inputs:** `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record).

**Result:** The property, in the unit of the coefficients of the record.

**It fails when:** `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.

**Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

## Compound names

### is_inchikey

**In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.

**More detail:** An [InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier) key is a fixed-length code that names a chemical in a standard way. This function checks only the form of the text: its length and the kinds of character in its three parts. It does not look the chemical up. The text `AAAAAAAAAAAAAA-BBBBBBBBBB-N` has the right form, and a text with a space does not. Lower-case letters and misplaced hyphens give false.

**How it fits:** [`Compound::new`](#compoundnew) calls it to check an InChIKey. You can call it alone to check text before you build a key.

**Inputs:** `key`: the text to check.

**Result:** True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.

**It fails when:** It never fails. It gives false for a text of the wrong form.

**Method:** The function checks the length and the character classes of the three parts of the key.

### Compound::new

**In plain words:** Makes a checked key for a chemical from its name and, if you have them, its InChIKey and PubChem CID. Use it to label your records.

**More detail:** A compound key labels one chemical. It holds a name and, if you have them, an [InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier) key and a [PubChem](https://en.wikipedia.org/wiki/PubChem) number (the CID). The library does not use CAS numbers. The key borrows the text that you give. It does not copy the text and does not change it, so spaces in the name stay.

**How it fits:** It uses [`is_inchikey`](#is_inchikey) to check the InChIKey. [`parse_record`](#parse_record) makes the key for each record of your file.

**Inputs:** `name`: the name of the chemical (not empty, not only white space). `inchikey`: an InChIKey or nothing (must pass `is_inchikey`). `cid`: a PubChem CID or nothing (above 0).

**Result:** A key that holds the name and the identifiers.

**It fails when:** The name is empty, the InChIKey has the wrong form, or the CID is 0.

**Method:** The function checks the name, then the InChIKey, then the CID, and keeps them without a copy.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Batch functions

A batch function runs one single-value function for many temperatures in one call. You give a list of temperatures and a list for the results. `batch_kernel` tells you which kernel does the work.

### batch_kernel
**In plain words:** Tells you which kernel the batch functions use.
**More detail:** The batch functions run the same maths as the single-value functions on many values at once. Without the cargo feature `simd`, the kernel is `scalar`. With `simd`, the kernel is `avx2` when the processor supports AVX2, `neon` on ARM64, or `scalar` when neither supported SIMD kernel is available.
**How it fits:** Use it to log which kernel runs the batch functions, for example [`dippr_100_batch`](#dippr_100_batch).
**Inputs:** None.
**Result:** The text `scalar` without `simd`; with `simd`, `avx2` on a processor with AVX2, `neon` on ARM64, or `scalar` when no supported SIMD kernel is available.
**It fails when:** It does not fail.
**Method:** It returns `scalar` without `simd`. With `simd`, it returns `avx2` when AVX2 is available, `neon` on ARM64, and `scalar` otherwise.

### dippr_100_batch
**In plain words:** Runs `dippr_100` for many temperatures in one call.
**More detail:** This function runs `dippr_100` for each temperature of the list `t` and writes the results into `out`. Each slot of `out` holds the same value, or the same error, as the single call gives for that temperature. A bad temperature in one slot does not stop the others. The two lists must have the same length. If they do not, the function writes nothing and returns an error. The library has batch functions for only these three forms, which are sums of powers of the temperature.
**How it fits:** Use [`dippr_100`](#dippr_100) for one temperature. [`batch_kernel`](#batch_kernel) tells you which kernel runs.
**Inputs:** The coefficients, the temperatures `t` and `out`, as long as `t`.
**Result:** One result for each temperature, as `dippr_100` gives.
**It fails when:** `out` and `t` differ in length. Nothing is written.
**Method:** It calls `dippr_100` for each lane.

### nasa7_cp_r_batch
**In plain words:** Runs `nasa7_cp_r` for many temperatures in one call.
**More detail:** This function runs `nasa7_cp_r` for each temperature of the list `t` and writes the results into `out`. Each slot of `out` holds the same value, or the same error, as the single call gives for that temperature. A bad temperature in one slot does not stop the others. The two lists must have the same length. If they do not, the function writes nothing and returns an error. The library has batch functions for only these three forms, which are sums of powers of the temperature.
**How it fits:** Use [`nasa7_cp_r`](#nasa7_cp_r) for one temperature. [`batch_kernel`](#batch_kernel) tells you which kernel runs.
**Inputs:** The coefficients, the temperatures `t` and `out`, as long as `t`.
**Result:** One result for each temperature, as `nasa7_cp_r` gives.
**It fails when:** `out` and `t` differ in length. Nothing is written.
**Method:** It calls `nasa7_cp_r` for each lane.

### shomate_cp_batch
**In plain words:** Runs `shomate_cp` for many temperatures in one call.
**More detail:** This function runs `shomate_cp` for each temperature of the list `t` and writes the results into `out`. Each slot of `out` holds the same value, or the same error, as the single call gives for that temperature. A bad temperature in one slot does not stop the others. The two lists must have the same length. If they do not, the function writes nothing and returns an error. The library has batch functions for only these three forms, which are sums of powers of the temperature.
**How it fits:** Use [`shomate_cp`](#shomate_cp) for one temperature. [`batch_kernel`](#batch_kernel) tells you which kernel runs.
**Inputs:** The coefficients, the temperatures `t` and `out`, as long as `t`.
**Result:** One result for each temperature, as `shomate_cp` gives.
**It fails when:** `out` and `t` differ in length. Nothing is written.
**Method:** It calls `shomate_cp` for each lane.

## Inverse functions

Each function below needs a range `t_lo` to `t_hi` in which the form rises all the way or falls all the way (it is checked on 64 steps). The root is found by bisection.

![A rising curve between t_lo and t_hi and a horizontal line at the target value y. Each step halves the interval and keeps the half that holds y, so the steps close in on the answer t. Illustration, not to scale.](../images/inverse-bisection.svg)

### wagner_temperature

**In plain words:** Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `p` is outside the pressures of the range.

**How it fits:** It is the reverse of [`wagner_pressure`](#wagner_pressure). For a 3-6 fit use [`wagner36_temperature`](#wagner36_temperature). For an Antoine fit, [`antoine_temperature`](#antoine_temperature) gives the answer in one step.

**Inputs:** `coef`, `tc`, `pc`: as for `wagner_pressure`. `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = wagner_temperature(&coef, 560.0, 4.5e6, p, 300.0, 500.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### wagner36_temperature

**In plain words:** Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `p` is outside the pressures of the range.

**How it fits:** It is the reverse of [`wagner36_pressure`](#wagner36_pressure). For a 2.5-5 fit use [`wagner_temperature`](#wagner_temperature).

**Inputs:** The same as `wagner_temperature`, with the coefficients of a 3-6 fit.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = wagner36_temperature(&coef, 560.0, 4.5e6, p, 300.0, 500.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_100_temperature

**In plain words:** Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_100`](#dippr_100). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_100_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_101_temperature

**In plain words:** Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_101`](#dippr_101). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_101_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_102_temperature

**In plain words:** Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_102`](#dippr_102). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_102_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_104_temperature

**In plain words:** Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_104`](#dippr_104). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_104_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_105_temperature

**In plain words:** Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_105`](#dippr_105). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_105_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_106_temperature

**In plain words:** Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_106`](#dippr_106). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 5 coefficients of the form. `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_106_temperature(&c, 600.0, y, 200.0, 500.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_107_temperature

**In plain words:** Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**More detail:** A forward function gives a value for a temperature. This function goes the other way: it finds the temperature for a value. It first checks on 64 equal steps that the function is [strictly monotone](https://en.wikipedia.org/wiki/Monotonic_function) on `t_lo` to `t_hi`, that is, it rises all the way or falls all the way. Then it halves the interval that holds the value again and again, which is the [bisection method](https://en.wikipedia.org/wiki/Bisection_method). The [intermediate value theorem](https://en.wikipedia.org/wiki/Intermediate_value_theorem) says that such a function takes each value in its range exactly once. The function gives an error when the range is not monotone, or when `y` is outside the values of the range.

**How it fits:** It is the reverse of [`dippr_107`](#dippr_107). The forward function and its coefficients must be the same.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_107_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

## Mixture rules

### kay_tc, kay_pc, kay_omega

**In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.

**More detail:** Kay's rule treats a mixture as if it were one chemical. Its critical temperature, critical pressure or [acentric factor](https://en.wikipedia.org/wiki/Acentric_factor) is the average of the values of the components, each weighted by its [mole fractions](https://en.wikipedia.org/wiki/Mole_fraction): `y = sum x_i v_i`. The mole fractions must be at least 0, and they must add up to 1 within 1e-9. The three functions differ only in the property that they average.

**How it fits:** Get the values of each component from your own data, or from [`joback_tc`](#joback_tc) and [`cg_tc`](#cg_tc). As a rough step, you can pass the mixture values to [`lee_kesler_pressure`](#lee_kesler_pressure), as if the mixture were one fluid.

**Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`.

**Result:** The mixture value in the unit of the inputs.

**It fails when:** `x` is empty, differs in length, does not sum to 1, or an entry is not valid.

**Example:** `let t = kay_tc(&[0.25, 0.75], &[400.0, 600.0])?;`

**Method:** `y = sum x_i v_i`.

### lorentz_sigma

**In plain words:** The collision diameter of an unlike pair: the mean of the two diameters.

**More detail:** The Lorentz rule gives the collision diameter for a pair of unlike molecules as the mean of the two diameters: `(sigma_i + sigma_j) / 2`. The diameter is the `sigma` of a [Lennard-Jones potential](https://en.wikipedia.org/wiki/Lennard-Jones_potential). The result has the unit of the inputs.

**How it fits:** Use it with [`berthelot_epsilon`](#berthelot_epsilon).

**Inputs:** `sigma_i`, `sigma_j`: diameters above 0.

**Result:** `(sigma_i + sigma_j) / 2`.

**It fails when:** A diameter is not finite or not above 0.

**Example:** `let s = lorentz_sigma(3.0, 4.0)?;`

**Method:** The Lorentz rule.

### berthelot_epsilon

**In plain words:** The energy parameter of an unlike pair, with an interaction parameter that you choose.

**More detail:** The Berthelot rule gives the energy parameter for a pair of unlike molecules: `(1 - k_ij) sqrt(eps_i eps_j)`. With `k_ij = 0` this is the plain geometric mean. You choose the interaction parameter `k_ij`. It must be below 1, so the energy is not negative. Together with [`lorentz_sigma`](#lorentz_sigma) it forms the Lorentz-Berthelot [combining rules](https://en.wikipedia.org/wiki/Combining_rules).

**How it fits:** Use it with [`lorentz_sigma`](#lorentz_sigma). Both functions give the values for a pair.

**Inputs:** `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean).

**Result:** `(1 - k_ij) * sqrt(eps_i * eps_j)`.

**It fails when:** An input is not valid.

**Example:** `let e = berthelot_epsilon(100.0, 400.0, 0.0)?;`

**Method:** The Berthelot rule with an interaction parameter.

### cg_tc_u

**In plain words:** The same calculation as [`cg_tc`](#cg_tc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `cg_tc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`cg_tc`](#cg_tc) when you have no uncertainty. Use [`cg_tc_propagate`](#cg_tc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `cg_tc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `cg_tc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `cg_tc`.

### cg_tc_propagate

**In plain words:** The lower-level form of [`cg_tc_u`](#cg_tc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`cg_tc_u`](#cg_tc_u). Use [`cg_tc`](#cg_tc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `cg_tc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `cg_tc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### cg_pc_u

**In plain words:** The same calculation as [`cg_pc`](#cg_pc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `cg_pc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`cg_pc`](#cg_pc) when you have no uncertainty. Use [`cg_pc_propagate`](#cg_pc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `cg_pc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `cg_pc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `cg_pc`.

### cg_pc_propagate

**In plain words:** The lower-level form of [`cg_pc_u`](#cg_pc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`cg_pc_u`](#cg_pc_u). Use [`cg_pc`](#cg_pc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `cg_pc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `cg_pc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### cg_vc_u

**In plain words:** The same calculation as [`cg_vc`](#cg_vc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `cg_vc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`cg_vc`](#cg_vc) when you have no uncertainty. Use [`cg_vc_propagate`](#cg_vc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `cg_vc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `cg_vc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `cg_vc`.

### cg_vc_propagate

**In plain words:** The lower-level form of [`cg_vc_u`](#cg_vc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`cg_vc_u`](#cg_vc_u). Use [`cg_vc`](#cg_vc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `cg_vc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `cg_vc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### cg_tb_u

**In plain words:** The same calculation as [`cg_tb`](#cg_tb), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `cg_tb`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`cg_tb`](#cg_tb) when you have no uncertainty. Use [`cg_tb_propagate`](#cg_tb_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `cg_tb`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `cg_tb`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `cg_tb`.

### cg_tb_propagate

**In plain words:** The lower-level form of [`cg_tb_u`](#cg_tb_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`cg_tb_u`](#cg_tb_u). Use [`cg_tb`](#cg_tb) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `cg_tb_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `cg_tb_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### cg_tm_u

**In plain words:** The same calculation as [`cg_tm`](#cg_tm), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `cg_tm`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`cg_tm`](#cg_tm) when you have no uncertainty. Use [`cg_tm_propagate`](#cg_tm_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `cg_tm`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `cg_tm`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `cg_tm`.

### cg_tm_propagate

**In plain words:** The lower-level form of [`cg_tm_u`](#cg_tm_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`cg_tm_u`](#cg_tm_u). Use [`cg_tm`](#cg_tm) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `cg_tm_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `cg_tm_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### cg_omega_u

**In plain words:** The same calculation as [`cg_omega`](#cg_omega), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `cg_omega`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`cg_omega`](#cg_omega) when you have no uncertainty. Use [`cg_omega_propagate`](#cg_omega_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `cg_omega`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `cg_omega`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `cg_omega`.

### cg_omega_propagate

**In plain words:** The lower-level form of [`cg_omega_u`](#cg_omega_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`cg_omega_u`](#cg_omega_u). Use [`cg_omega`](#cg_omega) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `cg_omega_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `cg_omega_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### rackett_volume_u

**In plain words:** The same calculation as [`rackett_volume`](#rackett_volume), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `rackett_volume`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`rackett_volume`](#rackett_volume) when you have no uncertainty. Use [`rackett_volume_propagate`](#rackett_volume_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `rackett_volume`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `rackett_volume`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `rackett_volume`.

### rackett_volume_propagate

**In plain words:** The lower-level form of [`rackett_volume_u`](#rackett_volume_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`rackett_volume_u`](#rackett_volume_u). Use [`rackett_volume`](#rackett_volume) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `rackett_volume_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `rackett_volume_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### rackett_volume_ref_u

**In plain words:** The same calculation as [`rackett_volume_ref`](#rackett_volume_ref), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `rackett_volume_ref`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`rackett_volume_ref`](#rackett_volume_ref) when you have no uncertainty. Use [`rackett_volume_ref_propagate`](#rackett_volume_ref_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `rackett_volume_ref`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `rackett_volume_ref`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `rackett_volume_ref`.

### rackett_volume_ref_propagate

**In plain words:** The lower-level form of [`rackett_volume_ref_u`](#rackett_volume_ref_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`rackett_volume_ref_u`](#rackett_volume_ref_u). Use [`rackett_volume_ref`](#rackett_volume_ref) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `rackett_volume_ref_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `rackett_volume_ref_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### costald_volume_u

**In plain words:** The same calculation as [`costald_volume`](#costald_volume), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `costald_volume`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`costald_volume`](#costald_volume) when you have no uncertainty. Use [`costald_volume_propagate`](#costald_volume_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `costald_volume`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `costald_volume`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `costald_volume`.

### costald_volume_propagate

**In plain words:** The lower-level form of [`costald_volume_u`](#costald_volume_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`costald_volume_u`](#costald_volume_u). Use [`costald_volume`](#costald_volume) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `costald_volume_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `costald_volume_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_tb_u

**In plain words:** The same calculation as [`joback_tb`](#joback_tb), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_tb`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_tb`](#joback_tb) when you have no uncertainty. Use [`joback_tb_propagate`](#joback_tb_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_tb`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_tb`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_tb`.

### joback_tb_propagate

**In plain words:** The lower-level form of [`joback_tb_u`](#joback_tb_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_tb_u`](#joback_tb_u). Use [`joback_tb`](#joback_tb) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_tb_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_tb_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_tm_u

**In plain words:** The same calculation as [`joback_tm`](#joback_tm), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_tm`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_tm`](#joback_tm) when you have no uncertainty. Use [`joback_tm_propagate`](#joback_tm_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_tm`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_tm`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_tm`.

### joback_tm_propagate

**In plain words:** The lower-level form of [`joback_tm_u`](#joback_tm_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_tm_u`](#joback_tm_u). Use [`joback_tm`](#joback_tm) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_tm_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_tm_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_tc_u

**In plain words:** The same calculation as [`joback_tc`](#joback_tc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_tc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_tc`](#joback_tc) when you have no uncertainty. Use [`joback_tc_propagate`](#joback_tc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_tc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_tc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_tc`.

### joback_tc_propagate

**In plain words:** The lower-level form of [`joback_tc_u`](#joback_tc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_tc_u`](#joback_tc_u). Use [`joback_tc`](#joback_tc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_tc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_tc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_pc_u

**In plain words:** The same calculation as [`joback_pc`](#joback_pc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_pc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_pc`](#joback_pc) when you have no uncertainty. Use [`joback_pc_propagate`](#joback_pc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_pc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_pc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_pc`.

### joback_pc_propagate

**In plain words:** The lower-level form of [`joback_pc_u`](#joback_pc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_pc_u`](#joback_pc_u). Use [`joback_pc`](#joback_pc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_pc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_pc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_vc_u

**In plain words:** The same calculation as [`joback_vc`](#joback_vc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_vc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_vc`](#joback_vc) when you have no uncertainty. Use [`joback_vc_propagate`](#joback_vc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_vc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_vc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_vc`.

### joback_vc_propagate

**In plain words:** The lower-level form of [`joback_vc_u`](#joback_vc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_vc_u`](#joback_vc_u). Use [`joback_vc`](#joback_vc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_vc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_vc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_hf_u

**In plain words:** The same calculation as [`joback_hf`](#joback_hf), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_hf`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_hf`](#joback_hf) when you have no uncertainty. Use [`joback_hf_propagate`](#joback_hf_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_hf`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_hf`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_hf`.

### joback_hf_propagate

**In plain words:** The lower-level form of [`joback_hf_u`](#joback_hf_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_hf_u`](#joback_hf_u). Use [`joback_hf`](#joback_hf) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_hf_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_hf_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_gf_u

**In plain words:** The same calculation as [`joback_gf`](#joback_gf), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_gf`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_gf`](#joback_gf) when you have no uncertainty. Use [`joback_gf_propagate`](#joback_gf_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_gf`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_gf`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_gf`.

### joback_gf_propagate

**In plain words:** The lower-level form of [`joback_gf_u`](#joback_gf_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_gf_u`](#joback_gf_u). Use [`joback_gf`](#joback_gf) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_gf_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_gf_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_hvap_u

**In plain words:** The same calculation as [`joback_hvap`](#joback_hvap), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_hvap`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_hvap`](#joback_hvap) when you have no uncertainty. Use [`joback_hvap_propagate`](#joback_hvap_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_hvap`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_hvap`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_hvap`.

### joback_hvap_propagate

**In plain words:** The lower-level form of [`joback_hvap_u`](#joback_hvap_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_hvap_u`](#joback_hvap_u). Use [`joback_hvap`](#joback_hvap) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_hvap_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_hvap_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### joback_hfus_u

**In plain words:** The same calculation as [`joback_hfus`](#joback_hfus), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `joback_hfus`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`joback_hfus`](#joback_hfus) when you have no uncertainty. Use [`joback_hfus_propagate`](#joback_hfus_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `joback_hfus`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `joback_hfus`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `joback_hfus`.

### joback_hfus_propagate

**In plain words:** The lower-level form of [`joback_hfus_u`](#joback_hfus_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`joback_hfus_u`](#joback_hfus_u). Use [`joback_hfus`](#joback_hfus) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `joback_hfus_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `joback_hfus_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### lydersen_tc_u

**In plain words:** The same calculation as [`lydersen_tc`](#lydersen_tc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `lydersen_tc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`lydersen_tc`](#lydersen_tc) when you have no uncertainty. Use [`lydersen_tc_propagate`](#lydersen_tc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `lydersen_tc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `lydersen_tc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `lydersen_tc`.

### lydersen_tc_propagate

**In plain words:** The lower-level form of [`lydersen_tc_u`](#lydersen_tc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`lydersen_tc_u`](#lydersen_tc_u). Use [`lydersen_tc`](#lydersen_tc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `lydersen_tc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `lydersen_tc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### lydersen_pc_u

**In plain words:** The same calculation as [`lydersen_pc`](#lydersen_pc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `lydersen_pc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`lydersen_pc`](#lydersen_pc) when you have no uncertainty. Use [`lydersen_pc_propagate`](#lydersen_pc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `lydersen_pc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `lydersen_pc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `lydersen_pc`.

### lydersen_pc_propagate

**In plain words:** The lower-level form of [`lydersen_pc_u`](#lydersen_pc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`lydersen_pc_u`](#lydersen_pc_u). Use [`lydersen_pc`](#lydersen_pc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `lydersen_pc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `lydersen_pc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### lydersen_vc_u

**In plain words:** The same calculation as [`lydersen_vc`](#lydersen_vc), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `lydersen_vc`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`lydersen_vc`](#lydersen_vc) when you have no uncertainty. Use [`lydersen_vc_propagate`](#lydersen_vc_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `lydersen_vc`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `lydersen_vc`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `lydersen_vc`.

### lydersen_vc_propagate

**In plain words:** The lower-level form of [`lydersen_vc_u`](#lydersen_vc_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`lydersen_vc_u`](#lydersen_vc_u). Use [`lydersen_vc`](#lydersen_vc) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `lydersen_vc_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `lydersen_vc_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### lorentz_sigma_u

**In plain words:** The same calculation as [`lorentz_sigma`](#lorentz_sigma), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `lorentz_sigma`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`lorentz_sigma`](#lorentz_sigma) when you have no uncertainty. Use [`lorentz_sigma_propagate`](#lorentz_sigma_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `lorentz_sigma`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `lorentz_sigma`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `lorentz_sigma`.

### lorentz_sigma_propagate

**In plain words:** The lower-level form of [`lorentz_sigma_u`](#lorentz_sigma_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`lorentz_sigma_u`](#lorentz_sigma_u). Use [`lorentz_sigma`](#lorentz_sigma) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `lorentz_sigma_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `lorentz_sigma_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### berthelot_epsilon_u

**In plain words:** The same calculation as [`berthelot_epsilon`](#berthelot_epsilon), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `berthelot_epsilon`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`berthelot_epsilon`](#berthelot_epsilon) when you have no uncertainty. Use [`berthelot_epsilon_propagate`](#berthelot_epsilon_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `berthelot_epsilon`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `berthelot_epsilon`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `berthelot_epsilon`.

### berthelot_epsilon_propagate

**In plain words:** The lower-level form of [`berthelot_epsilon_u`](#berthelot_epsilon_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`berthelot_epsilon_u`](#berthelot_epsilon_u). Use [`berthelot_epsilon`](#berthelot_epsilon) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `berthelot_epsilon_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `berthelot_epsilon_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### letsou_stiel_viscosity_u

**In plain words:** The same calculation as [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `letsou_stiel_viscosity`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`letsou_stiel_viscosity`](#letsou_stiel_viscosity) when you have no uncertainty. Use [`letsou_stiel_viscosity_propagate`](#letsou_stiel_viscosity_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `letsou_stiel_viscosity`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `letsou_stiel_viscosity`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `letsou_stiel_viscosity`.

### letsou_stiel_viscosity_propagate

**In plain words:** The lower-level form of [`letsou_stiel_viscosity_u`](#letsou_stiel_viscosity_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`letsou_stiel_viscosity_u`](#letsou_stiel_viscosity_u). Use [`letsou_stiel_viscosity`](#letsou_stiel_viscosity) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `letsou_stiel_viscosity_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `letsou_stiel_viscosity_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### chapman_enskog_viscosity_u

**In plain words:** The same calculation as [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `chapman_enskog_viscosity`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`chapman_enskog_viscosity`](#chapman_enskog_viscosity) when you have no uncertainty. Use [`chapman_enskog_viscosity_propagate`](#chapman_enskog_viscosity_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `chapman_enskog_viscosity`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `chapman_enskog_viscosity`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `chapman_enskog_viscosity`.

### chapman_enskog_viscosity_propagate

**In plain words:** The lower-level form of [`chapman_enskog_viscosity_u`](#chapman_enskog_viscosity_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`chapman_enskog_viscosity_u`](#chapman_enskog_viscosity_u). Use [`chapman_enskog_viscosity`](#chapman_enskog_viscosity) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `chapman_enskog_viscosity_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `chapman_enskog_viscosity_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### sato_riedel_conductivity_u

**In plain words:** The same calculation as [`sato_riedel_conductivity`](#sato_riedel_conductivity), for numbers that come with an uncertainty.

**More detail:** The value is the same as the value of `sato_riedel_conductivity`. The standard deviation comes from the exact derivatives of the formula. Near the end of an input range, the call gives the result with a near_limit warning that names the input.

**How it fits:** Use [`sato_riedel_conductivity`](#sato_riedel_conductivity) when you have no uncertainty. Use [`sato_riedel_conductivity_propagate`](#sato_riedel_conductivity_propagate) for arrays, linked inputs and the gradient.

**Inputs:** The same inputs as `sato_riedel_conductivity`, in the same order. Each real input is one measured number: a value and a standard deviation (0 for an exact input). A count or a flag stays plain.

**Result:** The same value as `sato_riedel_conductivity`, with its standard deviation and a warning when the nominal value is within 2 standard deviations of the end of an input range or of a corner of the formula.

**It fails when:** A standard deviation is negative, infinite or not a number, or the plain call would fail. A jump of the formula within 2 standard deviations gives an error for a function with one result.

**Method:** First-order propagation with exact derivatives of the formula of `sato_riedel_conductivity`.

### sato_riedel_conductivity_propagate

**In plain words:** The lower-level form of [`sato_riedel_conductivity_u`](#sato_riedel_conductivity_u). It takes arrays and gives the gradient too.

**More detail:** The call refuses a correlation matrix that is not symmetric, has a diagonal other than 1, or is not positive semidefinite. The gradient holds the derivative of every input, also of an exact input.

**How it fits:** It is the lower-level form of [`sato_riedel_conductivity_u`](#sato_riedel_conductivity_u). Use [`sato_riedel_conductivity`](#sato_riedel_conductivity) for the plain value.

**Inputs:** An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite).

**Result:** The result of `sato_riedel_conductivity_u` and the full gradient, also for an exact input.

**It fails when:** A standard deviation is negative, infinite or not a number, the matrix is not valid, or the plain call would fail.

**Method:** The same derivatives as `sato_riedel_conductivity_u`: variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### secondary_spectrum_u

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the two Abbe numbers are within 2 standard deviations of each other.

**How it fits:** Use [`secondary_spectrum`](#secondary_spectrum) when you have plain numbers.

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### secondary_spectrum_propagate

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the two Abbe numbers are within 2 standard deviations of each other.

**How it fits:** Use [`secondary_spectrum`](#secondary_spectrum) when you have plain numbers.

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### propagation_u

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`propagation`](#propagation) when you have plain numbers.

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### propagation_propagate

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`propagation`](#propagation) when you have plain numbers.

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_u

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thin_lens`](#thin_lens) when you have plain numbers.

**Inputs:** `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_propagate

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thin_lens`](#thin_lens) when you have plain numbers.

**Inputs:** `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_mirror_u

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_mirror`](#curved_mirror) when you have plain numbers.

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_mirror_propagate

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_mirror`](#curved_mirror) when you have plain numbers.

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_interface_u

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_interface`](#curved_interface) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_interface_propagate

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_interface`](#curved_interface) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### grin_medium_u

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. A gradient near 0 gives a corner with the `near_limit` warning.

**How it fits:** Use [`grin_medium`](#grin_medium) when you have plain numbers.

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### grin_medium_propagate

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. A gradient near 0 gives a corner with the `near_limit` warning.

**How it fits:** Use [`grin_medium`](#grin_medium) when you have plain numbers.

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_refract_u

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Near grazing incidence or total internal reflection an output is unavailable or carries a corner warning.

**How it fits:** Use [`real_refract`](#real_refract) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_refract_propagate

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Near grazing incidence or total internal reflection an output is unavailable or carries a corner warning.

**How it fits:** Use [`real_refract`](#real_refract) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_transfer_u

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`real_transfer`](#real_transfer) when you have plain numbers.

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_transfer_propagate

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`real_transfer`](#real_transfer) when you have plain numbers.

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### surface_seidel_u

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`surface_seidel`](#surface_seidel) when you have plain numbers.

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### surface_seidel_propagate

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`surface_seidel`](#surface_seidel) when you have plain numbers.

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### stop_shift_seidel_u

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`stop_shift_seidel`](#stop_shift_seidel) when you have plain numbers.

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### stop_shift_seidel_propagate

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`stop_shift_seidel`](#stop_shift_seidel) when you have plain numbers.

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_seidel_u

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no interior seam; a lens index within 2 standard deviations of 1 gives an unavailable output.

**How it fits:** Use [`thin_lens_seidel`](#thin_lens_seidel) when you have plain numbers.

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_seidel_propagate

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no interior seam; a lens index within 2 standard deviations of 1 gives an unavailable output.

**How it fits:** Use [`thin_lens_seidel`](#thin_lens_seidel) when you have plain numbers.

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### best_form_shape_u

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`best_form_shape`](#best_form_shape) when you have plain numbers.

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### best_form_shape_propagate

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`best_form_shape`](#best_form_shape) when you have plain numbers.

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### secondary_spectrum_u

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the two Abbe numbers are within 2 standard deviations of each other.

**How it fits:** Use [`secondary_spectrum`](#secondary_spectrum) when you have plain numbers.

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### secondary_spectrum_propagate

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. The result is unavailable when the two Abbe numbers are within 2 standard deviations of each other.

**How it fits:** Use [`secondary_spectrum`](#secondary_spectrum) when you have plain numbers.

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### propagation_u

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`propagation`](#propagation) when you have plain numbers.

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### propagation_propagate

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`propagation`](#propagation) when you have plain numbers.

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_u

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thin_lens`](#thin_lens) when you have plain numbers.

**Inputs:** `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_propagate

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`thin_lens`](#thin_lens) when you have plain numbers.

**Inputs:** `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_mirror_u

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_mirror`](#curved_mirror) when you have plain numbers.

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_mirror_propagate

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_mirror`](#curved_mirror) when you have plain numbers.

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_interface_u

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_interface`](#curved_interface) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### curved_interface_propagate

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`curved_interface`](#curved_interface) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### grin_medium_u

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. A gradient near 0 gives a corner with the `near_limit` warning.

**How it fits:** Use [`grin_medium`](#grin_medium) when you have plain numbers.

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### grin_medium_propagate

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. A gradient near 0 gives a corner with the `near_limit` warning.

**How it fits:** Use [`grin_medium`](#grin_medium) when you have plain numbers.

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_refract_u

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Near grazing incidence or total internal reflection an output is unavailable or carries a corner warning.

**How it fits:** Use [`real_refract`](#real_refract) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_refract_propagate

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. Near grazing incidence or total internal reflection an output is unavailable or carries a corner warning.

**How it fits:** Use [`real_refract`](#real_refract) when you have plain numbers.

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_transfer_u

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`real_transfer`](#real_transfer) when you have plain numbers.

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### real_transfer_propagate

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`real_transfer`](#real_transfer) when you have plain numbers.

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### surface_seidel_u

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`surface_seidel`](#surface_seidel) when you have plain numbers.

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### surface_seidel_propagate

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`surface_seidel`](#surface_seidel) when you have plain numbers.

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### stop_shift_seidel_u

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`stop_shift_seidel`](#stop_shift_seidel) when you have plain numbers.

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### stop_shift_seidel_propagate

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`stop_shift_seidel`](#stop_shift_seidel) when you have plain numbers.

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_seidel_u

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no interior seam; a lens index within 2 standard deviations of 1 gives an unavailable output.

**How it fits:** Use [`thin_lens_seidel`](#thin_lens_seidel) when you have plain numbers.

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### thin_lens_seidel_propagate

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no interior seam; a lens index within 2 standard deviations of 1 gives an unavailable output.

**How it fits:** Use [`thin_lens_seidel`](#thin_lens_seidel) when you have plain numbers.

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### best_form_shape_u

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`best_form_shape`](#best_form_shape) when you have plain numbers.

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.

### best_form_shape_propagate

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**More detail:** The value has the bits of the plain result. The standard deviation comes from the exact partial derivatives. A positive input less than 2 standard deviations above its edge gives the `near_limit` warning. There is no jump and no corner.

**How it fits:** Use [`best_form_shape`](#best_form_shape) when you have plain numbers.

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

**Method:** The standard deviation is the square root of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j], with exact derivatives g.
