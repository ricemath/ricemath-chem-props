import Foundation
import RiceMathChemProps

// A vapor pressure from three Antoine numbers, in the pressure unit of the numbers.
let pressure = try antoinePressure(4.0, 1200.0, -50.0, 300.0)
print(String(format: "%.6f", pressure))

// A wrong input throws an error that names the input.
do {
    _ = try antoinePressure(4.0, 1200.0, -50.0, Double.nan)
} catch let error as ChempropsError {
    print("\(error.kind) \(error.field)")
}

// The same call with a standard deviation on the temperature.
let result = try antoinePressure(
    Measured(4.0, stdDev: 0.0), Measured(1200.0, stdDev: 0.0),
    Measured(-50.0, stdDev: 0.0), Measured(300.0, stdDev: 1.0))
print(String(format: "%.6f %.6f", result.value, result.stdDev))
print(result.noteText ?? "no note")
