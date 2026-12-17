\name{chen_enthalpy}
\alias{chen_enthalpy}
\title{chen enthalpy}
\description{Calls the C library function rm_chemprops_chen_enthalpy and returns one number.}
\usage{chen_enthalpy(tc, pc, tb)}
\arguments{
\item{tc}{one number}
\item{pc}{one number}
\item{tb}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
