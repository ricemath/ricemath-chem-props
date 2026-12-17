\name{eucken_conductivity}
\alias{eucken_conductivity}
\title{eucken conductivity}
\description{Calls the C library function rm_chemprops_eucken_conductivity and returns one number.}
\usage{eucken_conductivity(mw, cv, eta)}
\arguments{
\item{mw}{one number}
\item{cv}{one number}
\item{eta}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
