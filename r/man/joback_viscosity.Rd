\name{joback_viscosity}
\alias{joback_viscosity}
\title{joback viscosity}
\description{Calls the C library function rm_chemprops_joback_viscosity and returns one number.}
\usage{joback_viscosity(mw, sums, t)}
\arguments{
\item{mw}{one number}
\item{sums}{a numeric vector of length 2}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
