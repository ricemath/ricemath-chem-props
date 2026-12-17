\name{shomate_enthalpy}
\alias{shomate_enthalpy}
\title{shomate enthalpy}
\description{Calls the C library function rm_chemprops_shomate_enthalpy and returns one number.}
\usage{shomate_enthalpy(c, t)}
\arguments{
\item{c}{a numeric vector of length 8}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
