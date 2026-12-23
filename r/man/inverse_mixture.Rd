\name{inverse_mixture}
\title{Inverse temperatures and mixture combining rules}
\description{Caller coefficients and fractions are passed to the C library. No property data is embedded.}
\alias{wagner_temperature}
\alias{wagner36_temperature}
\alias{dippr_100_temperature}
\alias{dippr_101_temperature}
\alias{dippr_102_temperature}
\alias{dippr_104_temperature}
\alias{dippr_105_temperature}
\alias{dippr_106_temperature}
\alias{dippr_107_temperature}
\alias{kay_tc}
\alias{kay_pc}
\alias{kay_omega}
\alias{lorentz_sigma}
\alias{berthelot_epsilon}
\usage{
wagner_temperature(coef, tc, pc, p, t_lo, t_hi)
wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)
dippr_100_temperature(c, y, t_lo, t_hi)
dippr_101_temperature(c, y, t_lo, t_hi)
dippr_102_temperature(c, y, t_lo, t_hi)
dippr_104_temperature(c, y, t_lo, t_hi)
dippr_105_temperature(c, y, t_lo, t_hi)
dippr_106_temperature(c, tc, y, t_lo, t_hi)
dippr_107_temperature(c, y, t_lo, t_hi)
kay_tc(x, tc)
kay_pc(x, pc)
kay_omega(x, omega)
lorentz_sigma(sigma_i, sigma_j)
berthelot_epsilon(eps_i, eps_j, k_ij)
}
\arguments{
\item{coef}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{tc}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{pc}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{p}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{t_lo}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{t_hi}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{c}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{y}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{x}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{omega}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{sigma_i}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{sigma_j}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{eps_i}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{eps_j}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
\item{k_ij}{Finite caller input; temperatures are in K, coefficients use caller units, x is a vector of mole fractions.}
}
\value{One number. Invalid inputs signal \code{chemprops_error}; a non-monotone or unbracketed inverse has no value.}
\examples{
wagner_temperature(c(-7.8, 1.6, -2.1, -2.9), 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0) # 250.000000
wagner36_temperature(c(-7.8, 1.6, -2.1, -2.9), 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0) # 250.000000
dippr_100_temperature(c(2.0, 0.5, 0.0, 0.0, 0.0), 127.0, 200.0, 450.0) # 250.000000
dippr_101_temperature(c(1.0, -100.0, 0.0, 0.0, 0.0), 1.8221188003905089, 200.0, 450.0) # 250.000000
dippr_102_temperature(c(1.0, 1.0, 0.0, 0.0), 250.0, 200.0, 450.0) # 250.000000
dippr_104_temperature(c(1.0, 100.0, 0.0, 0.0, 0.0), 1.4, 200.0, 450.0) # 250.000000
dippr_105_temperature(c(1.0, 0.25, 600.0, 0.3), 13.008606632701007, 200.0, 450.0) # 250.000000
dippr_106_temperature(c(0.5, 0.3, 0.0, 0.0, 0.0), 600.0, 0.4253486341099755, 200.0, 450.0) # 250.000000
dippr_107_temperature(c(1.0, 100.0, 500.0, 0.0, 300.0), 31.408731935228438, 200.0, 450.0) # 250.000000
kay_tc(c(0.25, 0.75), c(400.0, 520.0)) # 490.000000
kay_pc(c(0.25, 0.75), c(4000000.0, 3100000.0)) # 3325000.000000
kay_omega(c(0.25, 0.75), c(0.1, 0.3)) # 0.250000
lorentz_sigma(3.0, 4.0) # 3.500000
berthelot_epsilon(100.0, 400.0, 0.0) # 200.000000
}
