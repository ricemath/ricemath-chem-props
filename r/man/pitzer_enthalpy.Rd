\name{pitzer_enthalpy}
\alias{pitzer_enthalpy}
\title{pitzer enthalpy}
\description{Calls the C library function rm_chemprops_pitzer_enthalpy and returns one number.}
\usage{pitzer_enthalpy(tc, omega, t)}
\arguments{
\item{tc}{one number}
\item{omega}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
