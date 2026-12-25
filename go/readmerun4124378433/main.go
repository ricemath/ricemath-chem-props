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

func ex75() {
result, err := chemprops.CgTcU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex76() {
result, err := chemprops.CgTcPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex77() {
result, err := chemprops.CgPcU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex78() {
result, err := chemprops.CgPcPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex79() {
result, err := chemprops.CgVcU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex80() {
result, err := chemprops.CgVcPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex81() {
result, err := chemprops.CgTbU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex82() {
result, err := chemprops.CgTbPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex83() {
result, err := chemprops.CgTmU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex84() {
result, err := chemprops.CgTmPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex85() {
result, err := chemprops.CgOmegaU(chemprops.Measured{Value: 2, StdDev: 0.1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex86() {
result, err := chemprops.CgOmegaPropagate([]float64{2}, []float64{0.1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex87() {
result, err := chemprops.RackettVolumeU(chemprops.Measured{Value: 500, StdDev: 2}, chemprops.Measured{Value: 4e+06, StdDev: 40000}, chemprops.Measured{Value: 0.27, StdDev: 0.002}, chemprops.Measured{Value: 300, StdDev: 2})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex88() {
result, err := chemprops.RackettVolumePropagate([]float64{500, 4e+06, 0.27, 300}, []float64{2, 40000, 0.002, 2}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex89() {
result, err := chemprops.RackettVolumeRefU(chemprops.Measured{Value: 500, StdDev: 1}, chemprops.Measured{Value: 0.27, StdDev: 0.002}, chemprops.Measured{Value: 290, StdDev: 0.5}, chemprops.Measured{Value: 0.0001, StdDev: 1e-06}, chemprops.Measured{Value: 300, StdDev: 1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex90() {
result, err := chemprops.RackettVolumeRefPropagate([]float64{500, 0.27, 290, 0.0001, 300}, []float64{1, 0.002, 0.5, 1e-06, 1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex91() {
result, err := chemprops.CostaldVolumeU(chemprops.Measured{Value: 500, StdDev: 1}, chemprops.Measured{Value: 0.0001, StdDev: 1e-06}, chemprops.Measured{Value: 0.3, StdDev: 0.01}, chemprops.Measured{Value: 300, StdDev: 1})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex92() {
result, err := chemprops.CostaldVolumePropagate([]float64{500, 0.0001, 0.3, 300}, []float64{1, 1e-06, 0.01, 1}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex93() {
result, err := chemprops.JobackTbU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex94() {
result, err := chemprops.JobackTbPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex95() {
result, err := chemprops.JobackTmU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex96() {
result, err := chemprops.JobackTmPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex97() {
result, err := chemprops.JobackTcU(chemprops.Measured{Value: 400, StdDev: 2}, chemprops.Measured{Value: 0.3, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex98() {
result, err := chemprops.JobackTcPropagate([]float64{400, 0.3}, []float64{2, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex99() {
result, err := chemprops.JobackPcU(chemprops.Measured{Value: 30, StdDev: 0.1}, chemprops.Measured{Value: 0.1, StdDev: 0.005})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex100() {
result, err := chemprops.JobackPcPropagate([]float64{30, 0.1}, []float64{0.1, 0.005}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex101() {
result, err := chemprops.JobackVcU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex102() {
result, err := chemprops.JobackVcPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex103() {
result, err := chemprops.JobackHfU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex104() {
result, err := chemprops.JobackHfPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex105() {
result, err := chemprops.JobackGfU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex106() {
result, err := chemprops.JobackGfPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex107() {
result, err := chemprops.JobackHvapU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex108() {
result, err := chemprops.JobackHvapPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex109() {
result, err := chemprops.JobackHfusU(chemprops.Measured{Value: 3, StdDev: 0.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex110() {
result, err := chemprops.JobackHfusPropagate([]float64{3}, []float64{0.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex111() {
record, err := chemprops.ParseRecord[float64]("example;;;p;dippr100;200;800;2 0.5 1e-3 1e-6 1e-9")
if err != nil {
	panic(err)
}
result, err := chemprops.RecordEvalU(record, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex112() {
record, err := chemprops.ParseRecord[float64]("example;;;p;dippr100;200;800;2 0.5 1e-3 1e-6 1e-9")
if err != nil {
	panic(err)
}
result, err := chemprops.RecordEvalPropagate(record, []float64{300}, []float64{3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex113() {
result, err := chemprops.LydersenTcU(chemprops.Measured{Value: 300, StdDev: 2}, chemprops.Measured{Value: 0.25, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex114() {
result, err := chemprops.LydersenTcPropagate([]float64{300, 0.25}, []float64{2, 0.01}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex115() {
result, err := chemprops.LydersenPcU(chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 0.7, StdDev: 0.007})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex116() {
result, err := chemprops.LydersenPcPropagate([]float64{100, 0.7}, []float64{1, 0.007}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex117() {
result, err := chemprops.LydersenVcU(chemprops.Measured{Value: 200, StdDev: 2})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex118() {
result, err := chemprops.LydersenVcPropagate([]float64{200}, []float64{2}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex119() {
result, err := chemprops.LorentzSigmaU(chemprops.Measured{Value: 3.4, StdDev: 0.034}, chemprops.Measured{Value: 4.2, StdDev: 0.042})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex120() {
result, err := chemprops.LorentzSigmaPropagate([]float64{3.4, 4.2}, []float64{0.034, 0.042}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex121() {
result, err := chemprops.BerthelotEpsilonU(chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 144, StdDev: 1.4}, chemprops.Measured{Value: 0.1, StdDev: 0.001})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex122() {
result, err := chemprops.BerthelotEpsilonPropagate([]float64{100, 144, 0.1}, []float64{1, 1.4, 0.001}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex123() {
result, err := chemprops.LetsouStielViscosityU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex124() {
result, err := chemprops.LetsouStielViscosityPropagate([]float64{500, 4000000, 0.3, 100, 300}, []float64{5, 40000, 0.003, 1, 3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex125() {
result, err := chemprops.ChapmanEnskogViscosityU(chemprops.Measured{Value: 28, StdDev: 0.28}, chemprops.Measured{Value: 3.7, StdDev: 0.037}, chemprops.Measured{Value: 90, StdDev: 0.9}, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex126() {
result, err := chemprops.ChapmanEnskogViscosityPropagate([]float64{28, 3.7, 90, 300}, []float64{0.28, 0.037, 0.9, 3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex127() {
result, err := chemprops.SatoRiedelConductivityU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 350, StdDev: 3.5}, chemprops.Measured{Value: 100, StdDev: 1}, chemprops.Measured{Value: 300, StdDev: 3})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex128() {
result, err := chemprops.SatoRiedelConductivityPropagate([]float64{500, 350, 100, 300}, []float64{5, 3.5, 1, 3}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex129() {
result, err := chemprops.EuckenConductivityU(chemprops.Measured{Value: 28, StdDev: 0.28}, chemprops.Measured{Value: 20.8, StdDev: 0.21}, chemprops.Measured{Value: 1.8e-05, StdDev: 1.8e-07})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex130() {
result, err := chemprops.EuckenConductivityPropagate([]float64{28, 20.8, 1.8e-05}, []float64{0.28, 0.21, 1.8e-07}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex131() {
result, err := chemprops.EuckenModifiedConductivityU(chemprops.Measured{Value: 28, StdDev: 0.28}, chemprops.Measured{Value: 20.8, StdDev: 0.21}, chemprops.Measured{Value: 1.8e-05, StdDev: 1.8e-07})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex132() {
result, err := chemprops.EuckenModifiedConductivityPropagate([]float64{28, 20.8, 1.8e-05}, []float64{0.28, 0.21, 1.8e-07}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex133() {
result, err := chemprops.AntoinePressureU(chemprops.Measured{Value: 10.2, StdDev: 0.1}, chemprops.Measured{Value: 1600, StdDev: 16}, chemprops.Measured{Value: -50, StdDev: 0.5}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex134() {
result, err := chemprops.AntoinePressurePropagate([]float64{10.2, 1600, -50, 350}, []float64{0.1, 16, 0.5, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex135() {
result, err := chemprops.AntoineTemperatureU(chemprops.Measured{Value: 10.2, StdDev: 0.1}, chemprops.Measured{Value: 1600, StdDev: 16}, chemprops.Measured{Value: -50, StdDev: 0.5}, chemprops.Measured{Value: 101325, StdDev: 1000})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex136() {
result, err := chemprops.AntoineTemperaturePropagate([]float64{10.2, 1600, -50, 101325}, []float64{0.1, 16, 0.5, 1000}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex137() {
result, err := chemprops.LeeKeslerPressureU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex138() {
result, err := chemprops.LeeKeslerPressurePropagate([]float64{500, 4000000, 0.3, 400}, []float64{5, 40000, 0.003, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex139() {
result, err := chemprops.AmbroseWaltonPressureU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex140() {
result, err := chemprops.AmbroseWaltonPressurePropagate([]float64{500, 4000000, 0.3, 400}, []float64{5, 40000, 0.003, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex141() {
result, err := chemprops.AcentricFactorU(chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 300000, StdDev: 3000})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex142() {
result, err := chemprops.AcentricFactorPropagate([]float64{4000000, 300000}, []float64{40000, 3000}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex143() {
result, err := chemprops.LeeKeslerAcentricU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex144() {
result, err := chemprops.LeeKeslerAcentricPropagate([]float64{500, 4000000, 350}, []float64{5, 40000, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex145() {
result, err := chemprops.WatsonEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 350, StdDev: 3.5}, chemprops.Measured{Value: 30000, StdDev: 300}, chemprops.Measured{Value: 0.38, StdDev: 0.0038}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex146() {
result, err := chemprops.WatsonEnthalpyPropagate([]float64{500, 350, 30000, 0.38, 400}, []float64{5, 3.5, 300, 0.0038, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex147() {
result, err := chemprops.PitzerEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 0.3, StdDev: 0.003}, chemprops.Measured{Value: 400, StdDev: 4})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex148() {
result, err := chemprops.PitzerEnthalpyPropagate([]float64{500, 0.3, 400}, []float64{5, 0.003, 4}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex149() {
result, err := chemprops.RiedelEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex150() {
result, err := chemprops.RiedelEnthalpyPropagate([]float64{500, 4000000, 350}, []float64{5, 40000, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex151() {
result, err := chemprops.ChenEnthalpyU(chemprops.Measured{Value: 500, StdDev: 5}, chemprops.Measured{Value: 4000000, StdDev: 40000}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
}

func ex152() {
result, err := chemprops.ChenEnthalpyPropagate([]float64{500, 4000000, 350}, []float64{5, 40000, 3.5}, nil)
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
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
	fmt.Println("=== 75")
	ex75()
	fmt.Println("=== 76")
	ex76()
	fmt.Println("=== 77")
	ex77()
	fmt.Println("=== 78")
	ex78()
	fmt.Println("=== 79")
	ex79()
	fmt.Println("=== 80")
	ex80()
	fmt.Println("=== 81")
	ex81()
	fmt.Println("=== 82")
	ex82()
	fmt.Println("=== 83")
	ex83()
	fmt.Println("=== 84")
	ex84()
	fmt.Println("=== 85")
	ex85()
	fmt.Println("=== 86")
	ex86()
	fmt.Println("=== 87")
	ex87()
	fmt.Println("=== 88")
	ex88()
	fmt.Println("=== 89")
	ex89()
	fmt.Println("=== 90")
	ex90()
	fmt.Println("=== 91")
	ex91()
	fmt.Println("=== 92")
	ex92()
	fmt.Println("=== 93")
	ex93()
	fmt.Println("=== 94")
	ex94()
	fmt.Println("=== 95")
	ex95()
	fmt.Println("=== 96")
	ex96()
	fmt.Println("=== 97")
	ex97()
	fmt.Println("=== 98")
	ex98()
	fmt.Println("=== 99")
	ex99()
	fmt.Println("=== 100")
	ex100()
	fmt.Println("=== 101")
	ex101()
	fmt.Println("=== 102")
	ex102()
	fmt.Println("=== 103")
	ex103()
	fmt.Println("=== 104")
	ex104()
	fmt.Println("=== 105")
	ex105()
	fmt.Println("=== 106")
	ex106()
	fmt.Println("=== 107")
	ex107()
	fmt.Println("=== 108")
	ex108()
	fmt.Println("=== 109")
	ex109()
	fmt.Println("=== 110")
	ex110()
	fmt.Println("=== 111")
	ex111()
	fmt.Println("=== 112")
	ex112()
	fmt.Println("=== 113")
	ex113()
	fmt.Println("=== 114")
	ex114()
	fmt.Println("=== 115")
	ex115()
	fmt.Println("=== 116")
	ex116()
	fmt.Println("=== 117")
	ex117()
	fmt.Println("=== 118")
	ex118()
	fmt.Println("=== 119")
	ex119()
	fmt.Println("=== 120")
	ex120()
	fmt.Println("=== 121")
	ex121()
	fmt.Println("=== 122")
	ex122()
	fmt.Println("=== 123")
	ex123()
	fmt.Println("=== 124")
	ex124()
	fmt.Println("=== 125")
	ex125()
	fmt.Println("=== 126")
	ex126()
	fmt.Println("=== 127")
	ex127()
	fmt.Println("=== 128")
	ex128()
	fmt.Println("=== 129")
	ex129()
	fmt.Println("=== 130")
	ex130()
	fmt.Println("=== 131")
	ex131()
	fmt.Println("=== 132")
	ex132()
	fmt.Println("=== 133")
	ex133()
	fmt.Println("=== 134")
	ex134()
	fmt.Println("=== 135")
	ex135()
	fmt.Println("=== 136")
	ex136()
	fmt.Println("=== 137")
	ex137()
	fmt.Println("=== 138")
	ex138()
	fmt.Println("=== 139")
	ex139()
	fmt.Println("=== 140")
	ex140()
	fmt.Println("=== 141")
	ex141()
	fmt.Println("=== 142")
	ex142()
	fmt.Println("=== 143")
	ex143()
	fmt.Println("=== 144")
	ex144()
	fmt.Println("=== 145")
	ex145()
	fmt.Println("=== 146")
	ex146()
	fmt.Println("=== 147")
	ex147()
	fmt.Println("=== 148")
	ex148()
	fmt.Println("=== 149")
	ex149()
	fmt.Println("=== 150")
	ex150()
	fmt.Println("=== 151")
	ex151()
	fmt.Println("=== 152")
	ex152()
}
