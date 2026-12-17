\name{wagner36_pressure}
\alias{wagner36_pressure}
\title{wagner36 pressure}
\description{Calls the C library function rm_chemprops_wagner36_pressure and returns one number.}
\usage{wagner36_pressure(coef, tc, pc, t)}
\arguments{
\item{coef}{a numeric vector of length 4}
\item{tc}{one number}
\item{pc}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
