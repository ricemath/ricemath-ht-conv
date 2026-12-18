\name{ricemath.htconv-package}
\alias{ricemath.htconv-package}
\alias{ricemath.htconv}
\alias{htconv_estimate}
\alias{format.htconv_estimate}
\alias{print.htconv_estimate}
\alias{htconv_version}
\alias{error_kind}
\alias{error_kind_name}
\title{Convection correlations}
\description{
Estimates how well heat moves between a surface and a fluid.
Each function calls the C library.
}
\usage{
htconv_version()
error_kind(status)
error_kind_name(status)
}
\arguments{
\item{status}{A C status code.}
}
\value{
A correlation returns an object of class \code{htconv_estimate}.
\code{value} is the number. \code{out_of_range} is NULL or the name of the first input outside the validity range.
\code{htconv_version} returns the core version.
\code{error_kind} returns the low 8 bits of a status.
\code{error_kind_name} returns the name of that kind.
}
\details{
An input the C library rejects raises a condition of class \code{htconv_error}.
The R process keeps running, and a later call can succeed.
The source folder is \url{https://github.com/ricemath/ricemath-ht-conv/tree/main/r}.
}
