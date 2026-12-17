\name{wagner_pressure}
\alias{wagner_pressure}
\title{wagner pressure}
\description{Calls the C library function rm_chemprops_wagner_pressure and returns one number.}
\usage{wagner_pressure(coef, tc, pc, t)}
\arguments{
\item{coef}{a numeric vector of length 4}
\item{tc}{one number}
\item{pc}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
