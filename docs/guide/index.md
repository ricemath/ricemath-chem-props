# Chemical property how-to guides

Compute pure-component vapor pressure (Pa), heat capacity (J/(mol K)), molar volume (m³/mol), viscosity (Pa s), and other chemical properties with caller coefficients and group contributions. Choose a task below; every guide gives an example, input rules, errors, and numerical validation limits.

## What you can compute

The order follows the [README task groups](../../README.md#what-you-can-compute).

- [Compute vapor pressure and saturation temperature](vapor-pressure-and-saturation-temperature.md): Use Antoine, Wagner, Lee-Kesler, or Ambrose-Walton for pressure and inverse Antoine for temperature.
- [Evaluate DIPPR equation forms](dippr-equation-forms.md): Evaluate caller fits for temperature-dependent properties with the supported DIPPR forms.
- [Compute ideal-gas heat capacity, enthalpy, and entropy](ideal-gas-heat-capacity-enthalpy-entropy.md): Use NASA or Shomate coefficients and convert dimensionless NASA outputs to molar properties.
- [Estimate saturated liquid molar volume](saturated-liquid-molar-volume.md): Use Rackett, Spencer-Danner, or COSTALD with caller critical or reference properties.
- [Estimate viscosity and thermal conductivity](viscosity-and-thermal-conductivity.md): Estimate liquid or gas transport properties with Letsou-Stiel, Chapman-Enskog, Sato-Riedel, or Eucken.
- [Estimate enthalpy of vaporization](enthalpy-of-vaporization.md): Scale latent heat with Watson or estimate it with Pitzer, Riedel, or Chen.
- [Estimate properties from group contributions](properties-from-group-contributions.md): Supply method-specific sums for Joback-Reid, Lydersen, or Constantinou-Gani estimates.
- [Load and evaluate caller coefficients](load-and-evaluate-caller-coefficients.md): Parse a borrowed text record and evaluate its selected equation within inclusive temperature bounds.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a standard deviation and read the standard deviation of the result. The plain calls do not change.

## Which function do I need?

| Question or search words | Function or method | Guide |
|---|---|---|
| Vapor pressure, vapour pressure, saturation pressure, psat? | `antoine_pressure`, `wagner_pressure`, `wagner36_pressure`, `lee_kesler_pressure`, `ambrose_walton_pressure` | [Vapor pressure](vapor-pressure-and-saturation-temperature.md) |
| Saturation temperature, inverse Antoine, boiling temperature at a pressure? | `antoine_temperature` | [Saturation temperature](vapor-pressure-and-saturation-temperature.md) |
| Acentric factor from saturation pressure or normal boiling point? | `acentric_factor`, `lee_kesler_acentric` | [Acentric factors](vapor-pressure-and-saturation-temperature.md) |
| Temperature-dependent property from a DIPPR fit? | `dippr_100`, `dippr_101`, `dippr_102`, `dippr_104`, `dippr_105`, `dippr_106`, `dippr_107` | [DIPPR forms](dippr-equation-forms.md) |
| Ideal-gas cp, heat capacity, enthalpy, entropy, NASA 7-term or 9-term, Shomate? | `nasa7_cp_r`, `nasa9_cp_r` and their h/s functions; `shomate_cp`, `shomate_enthalpy`, `shomate_entropy` | [Ideal-gas properties](ideal-gas-heat-capacity-enthalpy-entropy.md) |
| Saturated liquid volume, molar volume, Rackett factor, COSTALD? | `rackett_volume`, `rackett_volume_ref`, `costald_volume` | [Liquid volume](saturated-liquid-molar-volume.md) |
| Liquid viscosity or gas viscosity, dynamic viscosity, eta? | `letsou_stiel_viscosity`, `chapman_enskog_viscosity` | [Viscosity](viscosity-and-thermal-conductivity.md) |
| Liquid or gas thermal conductivity, Eucken, Neufeld collision integral? | `sato_riedel_conductivity`, `eucken_conductivity`, `eucken_modified_conductivity`; Chapman-Enskog for viscosity | [Transport properties](viscosity-and-thermal-conductivity.md) |
| Latent heat, heat of vaporisation, enthalpy of vaporization, delta Hvap? | `watson_enthalpy`, `pitzer_enthalpy`, `riedel_enthalpy`, `chen_enthalpy` | [Vaporization enthalpy](enthalpy-of-vaporization.md) |
| Normal boiling point, melting point, critical constants from molecular groups? | `group_sum`; Joback-Reid, Lydersen, Constantinou-Gani | [Group contributions](properties-from-group-contributions.md) |
| Formation enthalpy, formation Gibbs energy, fusion enthalpy, Joback cp or viscosity? | `joback_hf`, `joback_gf`, `joback_hfus`, `joback_cp`, `joback_viscosity` | [Joback estimates](properties-from-group-contributions.md) |
| Acentric factor from group contributions? | `cg_omega` (Constantinou, Gani and O'Connell) | [Group estimates](properties-from-group-contributions.md) |
| Read my coefficients, semicolon-separated records, temperature bounds? | `parse_record`, `record_eval` | [Caller coefficient loader](load-and-evaluate-caller-coefficients.md) |

For the complete public API and validation measurements, see the [README function index](../../README.md#function-index). All coefficients are caller inputs; the crate includes no fluid database. API domains do not establish physical validity for a fluid. The [validation report](../validation-report.json) measures equation evaluation with invented inputs, not physical accuracy; [the plan](../../PLAN.md#sources-and-validation-routes) explains the routes and [provenance](../../PROVENANCE.md) records source limitations.
