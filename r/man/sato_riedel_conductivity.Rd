\name{sato_riedel_conductivity}
\alias{sato_riedel_conductivity}
\title{sato riedel conductivity}
\description{Calls the C library function rm_chemprops_sato_riedel_conductivity and returns one number.}
\usage{sato_riedel_conductivity(tc, tb, mw, t)}
\arguments{
\item{tc}{one number}
\item{tb}{one number}
\item{mw}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
