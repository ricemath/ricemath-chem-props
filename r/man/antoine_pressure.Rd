\name{antoine_pressure}
\alias{antoine_pressure}
\title{antoine pressure}
\description{Calls the C library function rm_chemprops_antoine_pressure and returns one number.}
\usage{antoine_pressure(a, b, c, t)}
\arguments{
\item{a}{one number}
\item{b}{one number}
\item{c}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
