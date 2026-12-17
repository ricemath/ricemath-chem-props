\name{watson_enthalpy}
\alias{watson_enthalpy}
\title{watson enthalpy}
\description{Calls the C library function rm_chemprops_watson_enthalpy and returns one number.}
\usage{watson_enthalpy(tc, t_ref, h_ref, n, t)}
\arguments{
\item{tc}{one number}
\item{t_ref}{one number}
\item{h_ref}{one number}
\item{n}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
