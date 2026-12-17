\name{lee_kesler_pressure}
\alias{lee_kesler_pressure}
\title{lee kesler pressure}
\description{Calls the C library function rm_chemprops_lee_kesler_pressure and returns one number.}
\usage{lee_kesler_pressure(tc, pc, omega, t)}
\arguments{
\item{tc}{one number}
\item{pc}{one number}
\item{omega}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
