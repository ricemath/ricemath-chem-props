\name{eucken_modified_conductivity}
\alias{eucken_modified_conductivity}
\title{eucken modified conductivity}
\description{Calls the C library function rm_chemprops_eucken_modified_conductivity and returns one number.}
\usage{eucken_modified_conductivity(mw, cv, eta)}
\arguments{
\item{mw}{one number}
\item{cv}{one number}
\item{eta}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
