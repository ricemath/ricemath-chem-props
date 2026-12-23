# ricemath-chem-props

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library works out the properties of one <abbr title="One chemical substance, rather than a mixture of substances.">pure chemical</abbr>. It tells you, for example, how hard the chemical pushes out of a liquid or how much heat it takes to warm it. 

You bring your own numbers for the chemical, and the library does the maths.

**What you can do with it:**

- Find the [<abbr title="The pressure of gas in balance with a liquid at a given temperature.">vapor pressure</abbr>](https://en.wikipedia.org/wiki/Vapor_pressure) of a liquid at a given temperature with [`antoine_pressure`](#antoine_pressure) or [`wagner_pressure`](#wagner_pressure).
- Find the temperature at which a liquid reaches a given pressure with [`antoine_temperature`](#antoine_temperature).
- Find the volume of one <abbr title="The unit for an amount of substance, containing a fixed number of molecules.">mole</abbr> of liquid with [`rackett_volume`](#rackett_volume).
- Find the heat that turns a liquid into gas with [`watson_enthalpy`](#watson_enthalpy).
- Find the heat that warms an <abbr title="A gas model in which molecules occupy no volume and exert no forces on each other between collisions.">ideal gas</abbr> with [`nasa7_cp_r`](#nasa7_cp_r) or [`shomate_cp`](#shomate_cp).
- Estimate the boiling point from the parts of a molecule with [`joback_tb`](#joback_tb).
- Read your own <abbr title="A fixed number used by an equation to calculate a property.">coefficient</abbr> lines from a text file with [`parse_record`](#parse_record).

**Who uses it:**

- A process engineer needs vapor pressure and heat numbers to size a pump, a boiler or a [<abbr title="Separating substances by boiling and condensing them.">distillation</abbr>](https://en.wikipedia.org/wiki/Distillation) column.
- A student needs the same numbers to check a hand calculation.
- A researcher who has only a molecular structure needs a first estimate of a property from [<abbr title="Estimating a property by adding amounts assigned to parts of a molecule.">group contributions</abbr>](https://en.wikipedia.org/wiki/Group-contribution_method).
- A software developer needs the same answers in Rust, Go, Python, JavaScript, C and other languages.

**Main topics:**

- [<abbr title="The volume occupied by one mole of a substance.">Molar volume</abbr>](https://en.wikipedia.org/wiki/Molar_volume): how much space one mole of liquid takes up.

- [Vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure) and [boiling](https://en.wikipedia.org/wiki/Boiling_point): how hard a liquid pushes out into the gas above it, and where it boils.
- [<abbr title="The heat needed to turn one mole of liquid into gas at a given temperature.">Enthalpy of vaporization</abbr>](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization): the heat that it takes to turn liquid into gas.
- [<abbr title="The heat needed to raise the temperature of a given amount by one kelvin.">Heat capacity</abbr>](https://en.wikipedia.org/wiki/Heat_capacity), [<abbr title="A property whose change gives the heat added at constant pressure.">enthalpy</abbr>](https://en.wikipedia.org/wiki/Enthalpy) and [<abbr title="A measure of how spread out the energy of a substance is.">entropy</abbr>](https://en.wikipedia.org/wiki/Entropy) of an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas): how a gas takes up heat.
- [<abbr title="How strongly a fluid resists flow.">Viscosity</abbr>](https://en.wikipedia.org/wiki/Viscosity) and [<abbr title="How readily a substance carries heat.">thermal conductivity</abbr>](https://en.wikipedia.org/wiki/Thermal_conductivity): how a fluid flows and how it carries heat.
- [Group contributions](https://en.wikipedia.org/wiki/Group-contribution_method): estimates from the parts of a molecule.

**A worked example.** You know the three <abbr title="An equation that uses three coefficients to calculate vapor pressure from temperature.">Antoine</abbr> numbers of a liquid and its temperature. Here the numbers are invented test numbers, not data for a real chemical: `a` = 4.5, `b` = 1500, `c` = -60 and `t` = 360. You call `antoine_pressure(4.5, 1500.0, -60.0, 360.0)`. The sum `t + c` is 300, so `log10(p) = 4.5 - 1500 / 300 = -0.5`. The result is `p` = 10^-0.5, which is 0.316227766... in the pressure unit of your numbers. This result is also checked by the example in the code of the function. Use the temperature unit required by your coefficients. Here `t + c` must be above 0. All four inputs must be finite. Use the result only within the temperature range of your coefficient fit.

![A flow chart. Your own coefficients and a temperature go into a function. A number comes out, and it can go into the next function.](../images/function-flow.svg)

*Figure 1. The path of one call (an illustration, not to scale).*

## Words to know

Terms link to English Wikipedia articles where available. Other terms have a short hover definition. Wikipedia is only a reading aid. The meaning in this library is the one written here.

- **[Pure compound](https://en.wikipedia.org/wiki/Chemical_substance):** one chemical, not a mixture.
- **<abbr title="A short equation that fits measured data, so that you can find a property from other numbers.">Correlation</abbr>:** a short equation that fits measured data. You put in numbers, and you get a property.
- **[Coefficients](https://en.wikipedia.org/wiki/Coefficient):** the fixed numbers of a correlation. You get them from your own source. The library has none.
- **[Vapor pressure](https://en.wikipedia.org/wiki/Vapor_pressure):** the pressure of the gas that is in balance with the liquid at a given temperature.
- **[Antoine equation](https://en.wikipedia.org/wiki/Antoine_equation):** a three-number correlation for vapor pressure.
- **<abbr title="A four-number equation for vapor pressure that needs the critical point.">Wagner equation</abbr>:** a four-number correlation for vapor pressure. It needs the critical point.
- **[Critical point](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)):** the highest temperature and pressure at which a liquid and its gas can both exist. `tc` is its temperature in K. `pc` is its pressure in Pa.
- **[Normal boiling point](https://en.wikipedia.org/wiki/Boiling_point):** the temperature at which the liquid boils at 101325 Pa. `tb` is this temperature in K.
- **[Acentric factor](https://en.wikipedia.org/wiki/Acentric_factor) (`omega`):** a number that tells how far a molecule is from a simple round shape. It has no unit.
- **<abbr title="The temperature divided by the critical temperature, so it has no unit.">Reduced temperature</abbr>:** the temperature divided by `tc`. It has no unit.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** the heat content of a substance. A change of enthalpy is the heat that you add at constant pressure.
- **[Enthalpy of vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization):** the heat that turns one mole of liquid into gas at one temperature.
- **[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity) (`cp`):** the heat that warms one mole of a substance by 1 K.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how spread out the energy of a substance is.
- **[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas):** a gas at low pressure, where the molecules do not affect each other.
- **[Mole](https://en.wikipedia.org/wiki/Mole_(unit)):** a fixed, very large number of molecules. A mole is the unit of amount.
- **[Molar volume](https://en.wikipedia.org/wiki/Molar_volume):** the volume of one mole, in m³/mol.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity):** how much a fluid resists flow, in Pa s. Honey has a high viscosity.
- **[Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity):** how well a substance carries heat, in W/(m K).
- **<abbr title="A set of numbered equations, 100 to 107, that fit properties against temperature.">DIPPR forms</abbr>:** a set of numbered equations (100 to 107) that fit properties against temperature.
- **[NASA polynomials](https://en.wikipedia.org/wiki/NASA_polynomials):** equations of 7 or 9 numbers for heat capacity, enthalpy and entropy of an ideal gas.
- **<abbr title="An equation of 8 numbers for the heat capacity, enthalpy and entropy of an ideal gas.">Shomate equation</abbr>:** an equation of 8 numbers for the same ideal-gas properties.
- **[Group contribution](https://en.wikipedia.org/wiki/Group-contribution_method):** a way to estimate a property from the parts (groups of atoms) of a molecule. Each part adds a fixed amount.
- **<abbr title="The total of the group counts times the amount of each group.">Group sum</abbr>:** the total of the counts of the groups times their amounts.
- **[Joback](https://en.wikipedia.org/wiki/Joback_method), <abbr title="A method that estimates critical properties from molecular group contributions.">Lydersen</abbr>, <abbr title="A method that estimates properties from molecular group contributions.">Constantinou-Gani</abbr>:** three group-contribution methods.
- **<abbr title="One line of text with the name of a chemical, a property, a form and its coefficients.">Record</abbr>:** one line of text with the name of a chemical, a property, a form and its coefficients.
- **[InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier#InChIKey):** a 27-character code that names a chemical in a standard way.
- **[PubChem](https://en.wikipedia.org/wiki/PubChem) CID:** the number of a chemical in the PubChem database.

## How the parts fit together

- **Vapor pressure and boiling:** [`antoine_pressure`](#antoine_pressure), [`wagner_pressure`](#wagner_pressure) and the related functions give a pressure from a temperature. [`antoine_temperature`](#antoine_temperature) and [`wagner_temperature`](#wagner_temperature) go the other way.
- **Liquid volume and enthalpy of vaporization:** [`rackett_volume`](#rackett_volume) and [`watson_enthalpy`](#watson_enthalpy) need `tc` and often `pc`, `tb` or `omega`.
- **DIPPR forms, NASA polynomials and Shomate:** [`dippr_100`](#dippr_100), [`nasa7_cp_r`](#nasa7_cp_r) and [`shomate_cp`](#shomate_cp) evaluate your own coefficient numbers against a temperature.
- **Viscosity and thermal conductivity:** [`letsou_stiel_viscosity`](#letsou_stiel_viscosity) and [`eucken_conductivity`](#eucken_conductivity) estimate these two properties.
- **Group contributions:** [`joback_tb`](#joback_tb), [`joback_tc`](#joback_tc) and [`joback_pc`](#joback_pc) estimate constants from group counts.
- **Coefficient loader and compound names:** [`parse_record`](#parse_record) turns a text line into a record. Pass that record and a temperature to [`record_eval`](#record_eval). It checks the record's temperature limits before evaluating its equation.
- **<abbr title="Equations that combine the properties and amounts of several pure substances.">Mixture rules</abbr>:** [`kay_tc`, `kay_pc`, `kay_omega`](#kay_tc-kay_pc-kay_omega) average the constants of the components.

The usual call order has three steps. First, get the constants of the chemical, either from your own source or from a group-contribution function such as `joback_tc`. For a group method, first call [`group_sum`](#group_sum) with your counts and contributions. Pass the sum to the chosen estimate. Second, call a property function with those constants and a temperature. Third, pass the result to the next call. For example, `tc` and `pc` from `joback_tc` and `joback_pc` can feed `wagner_pressure`, and the result of [`acentric_factor`](#acentric_factor) can feed [`lee_kesler_pressure`](#lee_kesler_pressure). Pass the viscosity and heat capacity to [`eucken_conductivity`](#eucken_conductivity) when you need gas thermal conductivity.

Some jobs have more than one way. For vapor pressure, use `antoine_pressure` when you have 3 Antoine numbers, and use `wagner_pressure` when you have the critical point and 4 Wagner numbers. When you know the pressure and need the temperature, use the inverse function of the same family. A group-contribution result is an estimate. Your own measured coefficients are better when you have them.

![A map of the function groups. Counts and contributions feed group_sum, then property estimates and property calls. Separate coefficients feed ideal-gas heat calls.](../images/function-groups.svg)

*Figure 2. The function groups and the constants that feed them (an illustration, not to scale).*

## Vapor pressure and boiling

Temperatures are in K. Pressures are in Pa unless the coefficients use another unit.

### antoine_pressure

**In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0).

**Result:** The vapor pressure, in the pressure unit of your numbers.

**It fails when:** An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.

**Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### antoine_temperature

**In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0).

**Result:** The temperature, in the unit of your numbers.

**It fails when:** An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.

**Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### wagner_pressure

**In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### wagner36_pressure

**In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### lee_kesler_pressure

**In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### ambrose_walton_pressure

**In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Ambrose-Walton corresponding-states equation.

### acentric_factor

**In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.

**Inputs:** `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `pc` or `psat` is not finite or is 0 or less.

**Method:** The definition, `omega = -log10(psat / pc) - 1`.

### lee_kesler_acentric

**In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The acentric factor. It has no unit.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.

**Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

## Liquid volume

### rackett_volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`).

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Spencer-Danner form of the Rackett equation.

### rackett_volume_ref

**In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.

**Inputs:** `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The molar volume at `t` in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### costald_volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.

**Inputs:** `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95.

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.

**Method:** The COSTALD equation of Hankinson and Thomson.

## Enthalpy of vaporization

### watson_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.

**Inputs:** `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization at `t`, in the unit of `h_ref`.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.

**Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### pitzer_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.

**Inputs:** `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.

**Method:** The Pitzer corresponding-states equation.

### riedel_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

**Method:** The Riedel equation.

### chen_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

**Method:** The Chen equation.

## DIPPR equation forms

In these functions, `c` holds your coefficients in the units of your source. The library has no DIPPR coefficients. `t` is the temperature in K (above 0).

### dippr_100

**In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### dippr_101

**In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients. It is always above 0.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### dippr_102

**In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### dippr_104

**In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### dippr_105

**In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.

**Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### dippr_106

**In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

**Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### dippr_107

**In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.

**Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

## Ideal-gas heat capacity, enthalpy and entropy

You choose the temperature range of your fit and pass its coefficients. `t` is the temperature in K (above 0).

### nasa7_cp_r

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 7-term polynomial for heat capacity.

### nasa7_h_rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 7-term polynomial for enthalpy.

### nasa7_s_r

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 7-term polynomial for entropy.

### nasa9_cp_r

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 9-term polynomial for heat capacity.

### nasa9_h_rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 9-term polynomial for enthalpy.

### nasa9_s_r

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The NASA 9-term polynomial for entropy.

### shomate_cp

**In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.

**Inputs:** `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### shomate_enthalpy

**In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The enthalpy change from 298.15 K, in kJ/mol.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The Shomate equation for enthalpy.

### shomate_entropy

**In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The entropy in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** The Shomate equation for entropy.

## Viscosity and thermal conductivity

Molar mass `mw` is in g/mol.

### letsou_stiel_viscosity

**In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).

**Method:** The Letsou-Stiel correlation with the reduced temperature.

### chapman_enskog_viscosity

**In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

**Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### sato_riedel_conductivity

**In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.

**Inputs:** `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.

**Method:** The Sato-Riedel correlation.

### eucken_conductivity

**In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

**Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### eucken_modified_conductivity

**In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

**Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

## Group contributions

You make each sum with `group_sum`, with the contributions from the paper of the method. The library has no table of groups.

### group_sum

**In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.

**Inputs:** `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`).

**Result:** The sum of each count times its amount. An empty list gives 0.

**It fails when:** A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.

**Method:** The sum of `counts[k] * values[k]`, added in order.

### joback_tb

**In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.

**Inputs:** `sum`: the Joback group sum for boiling point (finite).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `198 + sum`.

### joback_tm

**In plain words:** Estimates the melting point of a chemical from the groups in its molecule.

**Inputs:** `sum`: the Joback group sum for melting point (finite).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `122.5 + sum`.

### joback_tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite).

**Result:** The critical temperature in K.

**It fails when:** `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### joback_pc

**In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.

**Inputs:** `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.

**Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### joback_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Inputs:** `sum`: the Joback group sum for critical volume (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `(17.5 + sum) * 1e-6`.

### joback_hf

**In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.

**Inputs:** `sum`: the Joback group sum for enthalpy of formation (finite).

**Result:** The enthalpy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

**Method:** Joback: `(68.29 + sum) * 1e3`.

### joback_gf

**In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.

**Inputs:** `sum`: the Joback group sum for Gibbs energy (finite).

**Result:** The Gibbs energy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

**Method:** Joback: `(53.88 + sum) * 1e3`.

### joback_hvap

**In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.

**Inputs:** `sum`: the Joback group sum for enthalpy of vaporization (finite).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `(15.30 + sum) * 1e3`.

### joback_hfus

**In plain words:** Estimates the heat that melts one mole of a solid at its melting point.

**Inputs:** `sum`: the Joback group sum for enthalpy of fusion (finite).

**Result:** The enthalpy of fusion in J/mol.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

**Method:** Joback: `(-0.88 + sum) * 1e3`.

### joback_cp

**In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.

**Inputs:** `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

**Method:** Joback: a polynomial of the third degree in the temperature.

### joback_viscosity

**In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.

**Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### lydersen_tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical temperature in K.

**It fails when:** An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### lydersen_pc

**In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### lydersen_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Inputs:** `sum`: the Lydersen group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

**Method:** Lydersen: `(40 + sum) * 1e-6`.

### cg_tc

**In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The critical temperature in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `181.128 ln(sum)`.

### cg_pc

**In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### cg_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### cg_tb

**In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `204.359 ln(sum)`.

### cg_tm

**In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `102.425 ln(sum)`.

### cg_omega

**In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

**Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

## Coefficient loader

### parse_record

**In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.

**Inputs:** `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`.

**Result:** A record, or nothing for an empty line or a line that starts with `#`.

**It fails when:** The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.

**Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### record_eval

**In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.

**Inputs:** `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record).

**Result:** The property, in the unit of the coefficients of the record.

**It fails when:** `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.

**Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

## Compound names

### is_inchikey

**In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.

**Inputs:** `key`: the text to check.

**Result:** True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.

**It fails when:** It never fails. It gives false for a text of the wrong form.

**Method:** The function checks the length and the character classes of the three parts of the key.

### Compound::new

**In plain words:** Makes a checked key for a chemical from its name and, if you have them, its InChIKey and PubChem CID. Use it to label your records.

**Inputs:** `name`: the name of the chemical (not empty, not only white space). `inchikey`: an InChIKey or nothing (must pass `is_inchikey`). `cid`: a PubChem CID or nothing (above 0).

**Result:** A key that holds the name and the identifiers.

**It fails when:** The name is empty, the InChIKey has the wrong form, or the CID is 0.

**Method:** The function checks the name, then the InChIKey, then the CID, and keeps them without a copy.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### batch_kernel
**In plain words:** Tells you the name of the batch code.
**Inputs:** None.
**Result:** The text `scalar`.
**It fails when:** It does not fail.
**Method:** It returns a fixed name.

### dippr_100_batch
**In plain words:** Runs `dippr_100` for many temperatures in one call.
**Inputs:** The coefficients, the temperatures `t` and `out`, as long as `t`.
**Result:** One result for each temperature, as `dippr_100` gives.
**It fails when:** `out` and `t` differ in length. Nothing is written.
**Method:** It calls `dippr_100` for each lane.

### nasa7_cp_r_batch
**In plain words:** Runs `nasa7_cp_r` for many temperatures in one call.
**Inputs:** The coefficients, the temperatures `t` and `out`, as long as `t`.
**Result:** One result for each temperature, as `nasa7_cp_r` gives.
**It fails when:** `out` and `t` differ in length. Nothing is written.
**Method:** It calls `nasa7_cp_r` for each lane.

### shomate_cp_batch
**In plain words:** Runs `shomate_cp` for many temperatures in one call.
**Inputs:** The coefficients, the temperatures `t` and `out`, as long as `t`.
**Result:** One result for each temperature, as `shomate_cp` gives.
**It fails when:** `out` and `t` differ in length. Nothing is written.
**Method:** It calls `shomate_cp` for each lane.

## Inverse functions

Each function below needs a range `t_lo` to `t_hi` in which the form rises all the way or falls all the way (it is checked on 64 steps). The root is found by bisection.

### wagner_temperature

**In plain words:** Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `coef`, `tc`, `pc`: as for `wagner_pressure`. `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = wagner_temperature(&coef, 560.0, 4.5e6, p, 300.0, 500.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### wagner36_temperature

**In plain words:** Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** The same as `wagner_temperature`, with the coefficients of a 3-6 fit.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = wagner36_temperature(&coef, 560.0, 4.5e6, p, 300.0, 500.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_100_temperature

**In plain words:** Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_100_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_101_temperature

**In plain words:** Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_101_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_102_temperature

**In plain words:** Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 3 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_102_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_104_temperature

**In plain words:** Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_104_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_105_temperature

**In plain words:** Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 3 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_105_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_106_temperature

**In plain words:** Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 5 coefficients of the form. `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_106_temperature(&c, 600.0, y, 200.0, 500.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

### dippr_107_temperature

**In plain words:** Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Inputs:** `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`).

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

**Example:** `let t = dippr_107_temperature(&c, y, 200.0, 400.0)?;`

**Method:** Bracketed bisection on the present forward function (derived, no paper read).

## Mixture rules

### kay_tc, kay_pc, kay_omega

**In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.

**Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`.

**Result:** The mixture value in the unit of the inputs.

**It fails when:** `x` is empty, differs in length, does not sum to 1, or an entry is not valid.

**Example:** `let t = kay_tc(&[0.25, 0.75], &[400.0, 600.0])?;`

**Method:** `y = sum x_i v_i`.

### lorentz_sigma

**In plain words:** The collision diameter of an unlike pair: the mean of the two diameters.

**Inputs:** `sigma_i`, `sigma_j`: diameters above 0.

**Result:** `(sigma_i + sigma_j) / 2`.

**It fails when:** A diameter is not finite or not above 0.

**Example:** `let s = lorentz_sigma(3.0, 4.0)?;`

**Method:** The Lorentz rule.

### berthelot_epsilon

**In plain words:** The energy parameter of an unlike pair, with an interaction parameter that you choose.

**Inputs:** `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean).

**Result:** `(1 - k_ij) * sqrt(eps_i * eps_j)`.

**It fails when:** An input is not valid.

**Example:** `let e = berthelot_epsilon(100.0, 400.0, 0.0)?;`

**Method:** The Berthelot rule with an interaction parameter.
