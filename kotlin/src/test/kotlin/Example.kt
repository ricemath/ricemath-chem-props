import com.ricemath.chemprops.ChempropsException
import com.ricemath.chemprops.Measured
import com.ricemath.chemprops.kotlin.antoinePressure

fun main() {
    val pressure = antoinePressure(a = 4.0, b = 1200.0, c = -50.0, t = 300.0)
    println("vapor pressure: $pressure")
    val measured =
        antoinePressure(Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), Measured(300.0, 0.5))
    println("same value: ${measured.value() == pressure}")
    println("has standard deviation: ${measured.stdDev() > 0.0}")
    try {
        antoinePressure(a = 4.0, b = 1200.0, c = -50.0, t = Double.NaN)
    } catch (e: ChempropsException) {
        println("error kind: ${e.kind()}")
        println("error field: ${e.field()}")
        println("error reason: ${e.reason()}")
    }
}
