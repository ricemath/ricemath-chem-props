\name{riedel_enthalpy}
\alias{riedel_enthalpy}
\title{riedel enthalpy}
\description{Calls the C library function rm_chemprops_riedel_enthalpy and returns one number.}
\usage{riedel_enthalpy(tc, pc, tb)}
\arguments{
\item{tc}{one number}
\item{pc}{one number}
\item{tb}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
