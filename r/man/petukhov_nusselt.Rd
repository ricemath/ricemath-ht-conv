\name{petukhov_nusselt}
\alias{petukhov_nusselt}
\alias{petukhov_nusselt_f32}
\title{petukhov_nusselt}
\description{
Tells you how well heat moves in a smooth tube over a very wide range of flows, when you know the friction factor. Use it when the Reynolds number is large or the Prandtl number is far from 1.
}
\usage{
petukhov_nusselt(re, pr, fd)
petukhov_nusselt_f32(re, pr, fd)
}
\arguments{
\item{re}{Input of petukhov_nusselt. See the README for its unit and limits.}
\item{pr}{Input of petukhov_nusselt. See the README for its unit and limits.}
\item{fd}{Input of petukhov_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
