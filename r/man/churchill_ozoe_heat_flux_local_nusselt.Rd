\name{churchill_ozoe_heat_flux_local_nusselt}
\alias{churchill_ozoe_heat_flux_local_nusselt}
\alias{churchill_ozoe_heat_flux_local_nusselt_f32}
\title{churchill_ozoe_heat_flux_local_nusselt}
\description{
Tells you how well heat moves at one spot on an evenly heated plate with smooth flow. Use it when the fluid has a Prandtl number outside the range of the simpler plate formula.
}
\usage{
churchill_ozoe_heat_flux_local_nusselt(re, pr)
churchill_ozoe_heat_flux_local_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of churchill_ozoe_heat_flux_local_nusselt. See the README for its unit and limits.}
\item{pr}{Input of churchill_ozoe_heat_flux_local_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
