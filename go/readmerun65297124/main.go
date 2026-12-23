package main

import (
	"errors"
	"fmt"
	"math"

	chemprops "ricemath.com/chem-props"
)

var _ = errors.Is
var _ = math.Pi

func ex0() {
value, err := chemprops.AntoinePressure(10.2, 1600.0, -50.0, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex1() {
value, err := chemprops.AntoineTemperature(10.2, 1600.0, -50.0, 101325.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex2() {
value, err := chemprops.WagnerPressure([4]float64{-7.5, 1.5, -2.5, -3.0}, 500.0, 4.0e6, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex3() {
value, err := chemprops.Wagner36Pressure([4]float64{-7.5, 1.5, -2.5, -3.0}, 500.0, 4.0e6, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex4() {
value, err := chemprops.LeeKeslerPressure(500.0, 4.0e6, 0.3, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex5() {
value, err := chemprops.AmbroseWaltonPressure(500.0, 4.0e6, 0.3, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex6() {
value, err := chemprops.AcentricFactor(4.0e6, 3.0e5)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex7() {
value, err := chemprops.LeeKeslerAcentric(500.0, 4.0e6, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex8() {
value, err := chemprops.RackettVolume(500.0, 4.0e6, 0.27, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex9() {
value, err := chemprops.RackettVolumeRef(500.0, 0.27, 300.0, 1.0e-4, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex10() {
value, err := chemprops.CostaldVolume(500.0, 1.5e-4, 0.3, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex11() {
value, err := chemprops.WatsonEnthalpy(500.0, 350.0, 3.0e4, 0.38, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex12() {
value, err := chemprops.PitzerEnthalpy(500.0, 0.3, 400.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex13() {
value, err := chemprops.RiedelEnthalpy(500.0, 4.0e6, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex14() {
value, err := chemprops.ChenEnthalpy(500.0, 4.0e6, 350.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex15() {
value, err := chemprops.Dippr100([5]float64{1.0, 0.01, 1.0e-5, 0.0, 0.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex16() {
value, err := chemprops.Dippr101([5]float64{50.0, -2000.0, -5.0, 1.0e-5, 2.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex17() {
value, err := chemprops.Dippr102([4]float64{1.0e-6, 0.9, 100.0, 0.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex18() {
value, err := chemprops.Dippr104([5]float64{0.1, -10.0, 1.0e5, -1.0e12, 1.0e14}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex19() {
value, err := chemprops.Dippr105([4]float64{2000.0, 0.27, 500.0, 0.28}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex20() {
value, err := chemprops.Dippr106([5]float64{5.0e7, 0.38, 0.0, 0.0, 0.0}, 500.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex21() {
value, err := chemprops.Dippr107([5]float64{3.0e4, 1.0e5, 1500.0, 5.0e4, 700.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex22() {
value, err := chemprops.WagnerTemperature([4]float64{-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex23() {
value, err := chemprops.Wagner36Temperature([4]float64{-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex24() {
value, err := chemprops.Dippr100Temperature([5]float64{2.0, 0.5, 0.0, 0.0, 0.0}, 127.0, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex25() {
value, err := chemprops.Dippr101Temperature([5]float64{1.0, -100.0, 0.0, 0.0, 0.0}, 1.8221188003905089, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex26() {
value, err := chemprops.Dippr102Temperature([4]float64{1.0, 1.0, 0.0, 0.0}, 250.0, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex27() {
value, err := chemprops.Dippr104Temperature([5]float64{1.0, 100.0, 0.0, 0.0, 0.0}, 1.4, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex28() {
value, err := chemprops.Dippr105Temperature([4]float64{1.0, 0.25, 600.0, 0.3}, 13.008606632701007, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex29() {
value, err := chemprops.Dippr106Temperature([5]float64{0.5, 0.3, 0.0, 0.0, 0.0}, 600.0, 0.4253486341099755, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex30() {
value, err := chemprops.Dippr107Temperature([5]float64{1.0, 100.0, 500.0, 0.0, 300.0}, 31.408731935228438, 200.0, 450.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex31() {
value, err := chemprops.KayTc([]float64{0.5, 0.25, 0.25}, []float64{400.0, 520.0, 610.0})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex32() {
value, err := chemprops.KayPc([]float64{0.5, 0.25, 0.25}, []float64{4000000.0, 3100000.0, 5500000.0})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex33() {
value, err := chemprops.KayOmega([]float64{0.25, 0.75}, []float64{0.2, 0.4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex34() {
value, err := chemprops.LorentzSigma(3.4, 4.2)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex35() {
value, err := chemprops.BerthelotEpsilon(100.0, 144.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex36() {
value, err := chemprops.Nasa7CpR([7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex37() {
value, err := chemprops.Nasa7HRt([7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex38() {
value, err := chemprops.Nasa7SR([7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex39() {
value, err := chemprops.Nasa9CpR([9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex40() {
value, err := chemprops.Nasa9HRt([9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex41() {
value, err := chemprops.Nasa9SR([9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex42() {
value, err := chemprops.ShomateCp([8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex43() {
value, err := chemprops.ShomateEnthalpy([8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex44() {
value, err := chemprops.ShomateEntropy([8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex45() {
value, err := chemprops.LetsouStielViscosity(500.0, 4.0e6, 0.3, 100.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex46() {
value, err := chemprops.ChapmanEnskogViscosity(28.0, 3.7, 90.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex47() {
value, err := chemprops.SatoRiedelConductivity(500.0, 350.0, 100.0, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex48() {
value, err := chemprops.EuckenConductivity(28.0, 20.8, 1.8e-5)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex49() {
value, err := chemprops.EuckenModifiedConductivity(28.0, 20.8, 1.8e-5)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex50() {
value, err := chemprops.GroupSum([]float64{2.0, 1.0}, []float64{0.0141, 0.0189})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex51() {
value, err := chemprops.JobackTb(150.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex52() {
value, err := chemprops.JobackTm(100.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex53() {
value, err := chemprops.JobackTc(350.0, 0.4)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex54() {
value, err := chemprops.JobackPc(20.0, 0.15)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex55() {
value, err := chemprops.JobackVc(200.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex56() {
value, err := chemprops.JobackHf(30.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex57() {
value, err := chemprops.JobackGf(20.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex58() {
value, err := chemprops.JobackHvap(25.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex59() {
value, err := chemprops.JobackHfus(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex60() {
value, err := chemprops.JobackCp([4]float64{50.0, 0.1, -1.0e-4, 1.0e-7}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex61() {
value, err := chemprops.JobackViscosity(100.0, [2]float64{800.0, 5.0}, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex62() {
value, err := chemprops.LydersenTc(350.0, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex63() {
value, err := chemprops.LydersenPc(100.0, 0.7)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex64() {
value, err := chemprops.LydersenVc(200.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex65() {
value, err := chemprops.CgTc(20.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex66() {
value, err := chemprops.CgPc(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex67() {
value, err := chemprops.CgVc(5.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex68() {
value, err := chemprops.CgTb(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex69() {
value, err := chemprops.CgTm(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex70() {
value, err := chemprops.CgOmega(5.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex71() {
record, err := chemprops.ParseRecord[float64]("example;;;vapor_pressure;antoine;270;350;10.2 1600.0 -50.0")
if err != nil {
	panic(err)
}
fmt.Println(record.Compound.Name(), record.Property, record.Form, record.Tmin, record.Tmax)
}

func ex72() {
record, err := chemprops.ParseRecord[float64]("example;;;vapor_pressure;antoine;270;350;10.2 1600.0 -50.0")
if err != nil {
	panic(err)
}
value, err := chemprops.RecordEval(record, 300.0)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", value)
}

func ex73() {
fmt.Println(chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
fmt.Println(chemprops.IsInchikey("not a key"))
}

func ex74() {
key := "AAAAAAAAAAAAAA-BBBBBBBBBB-N"
cid := uint64(1)
compound, err := chemprops.NewCompound[float64]("example", &key, &cid)
if err != nil {
	panic(err)
}
inchikey, _ := compound.Inchikey()
number, _ := compound.Cid()
fmt.Println(compound.Name(), inchikey, number)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
	fmt.Println("=== 42")
	ex42()
	fmt.Println("=== 43")
	ex43()
	fmt.Println("=== 44")
	ex44()
	fmt.Println("=== 45")
	ex45()
	fmt.Println("=== 46")
	ex46()
	fmt.Println("=== 47")
	ex47()
	fmt.Println("=== 48")
	ex48()
	fmt.Println("=== 49")
	ex49()
	fmt.Println("=== 50")
	ex50()
	fmt.Println("=== 51")
	ex51()
	fmt.Println("=== 52")
	ex52()
	fmt.Println("=== 53")
	ex53()
	fmt.Println("=== 54")
	ex54()
	fmt.Println("=== 55")
	ex55()
	fmt.Println("=== 56")
	ex56()
	fmt.Println("=== 57")
	ex57()
	fmt.Println("=== 58")
	ex58()
	fmt.Println("=== 59")
	ex59()
	fmt.Println("=== 60")
	ex60()
	fmt.Println("=== 61")
	ex61()
	fmt.Println("=== 62")
	ex62()
	fmt.Println("=== 63")
	ex63()
	fmt.Println("=== 64")
	ex64()
	fmt.Println("=== 65")
	ex65()
	fmt.Println("=== 66")
	ex66()
	fmt.Println("=== 67")
	ex67()
	fmt.Println("=== 68")
	ex68()
	fmt.Println("=== 69")
	ex69()
	fmt.Println("=== 70")
	ex70()
	fmt.Println("=== 71")
	ex71()
	fmt.Println("=== 72")
	ex72()
	fmt.Println("=== 73")
	ex73()
	fmt.Println("=== 74")
	ex74()
}
