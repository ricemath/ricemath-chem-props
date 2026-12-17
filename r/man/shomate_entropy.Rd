\name{shomate_entropy}
\alias{shomate_entropy}
\title{shomate entropy}
\description{Calls the C library function rm_chemprops_shomate_entropy and returns one number.}
\usage{shomate_entropy(c, t)}
\arguments{
\item{c}{a numeric vector of length 8}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
