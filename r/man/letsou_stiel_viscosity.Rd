\name{letsou_stiel_viscosity}
\alias{letsou_stiel_viscosity}
\title{letsou stiel viscosity}
\description{Calls the C library function rm_chemprops_letsou_stiel_viscosity and returns one number.}
\usage{letsou_stiel_viscosity(tc, pc, omega, mw, t)}
\arguments{
\item{tc}{one number}
\item{pc}{one number}
\item{omega}{one number}
\item{mw}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
