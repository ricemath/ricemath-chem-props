\name{antoine_temperature}
\alias{antoine_temperature}
\title{antoine temperature}
\description{Calls the C library function rm_chemprops_antoine_temperature and returns one number.}
\usage{antoine_temperature(a, b, c, p)}
\arguments{
\item{a}{one number}
\item{b}{one number}
\item{c}{one number}
\item{p}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
