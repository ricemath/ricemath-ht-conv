\name{hausen_nusselt}
\alias{hausen_nusselt}
\alias{hausen_nusselt_f32}
\title{hausen_nusselt}
\description{
Tells you how well heat moves in a tube with smooth flow, when the fluid is still warming up along the first part of the tube. Use it for short tubes with slow flow.
}
\usage{
hausen_nusselt(re, pr, d_over_l)
hausen_nusselt_f32(re, pr, d_over_l)
}
\arguments{
\item{re}{Input of hausen_nusselt. See the README for its unit and limits.}
\item{pr}{Input of hausen_nusselt. See the README for its unit and limits.}
\item{d_over_l}{Input of hausen_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
