\name{rackett_volume_ref}
\alias{rackett_volume_ref}
\title{rackett volume ref}
\description{Calls the C library function rm_chemprops_rackett_volume_ref and returns one number.}
\usage{rackett_volume_ref(tc, zra, t_ref, v_ref, t)}
\arguments{
\item{tc}{one number}
\item{zra}{one number}
\item{t_ref}{one number}
\item{v_ref}{one number}
\item{t}{one number}
}
\value{One number. Bad input signals an error of class \code{chemprops_error}.}
