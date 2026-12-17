\name{costald_volume}
\alias{costald_volume}
\title{costald volume}
\description{Calls the C library function rm_chemprops_costald_volume and returns one number.}
\usage{costald_volume(tc, v_star, omega, t)}
\arguments{
\item{tc}{one number}
\item{v_star}{one number}
\item{omega}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
