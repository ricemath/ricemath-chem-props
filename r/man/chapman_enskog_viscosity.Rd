\name{chapman_enskog_viscosity}
\alias{chapman_enskog_viscosity}
\title{chapman enskog viscosity}
\description{Calls the C library function rm_chemprops_chapman_enskog_viscosity and returns one number.}
\usage{chapman_enskog_viscosity(mw, sigma, eps_k, t)}
\arguments{
\item{mw}{one number}
\item{sigma}{one number}
\item{eps_k}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
