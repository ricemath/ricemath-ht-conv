\name{sieder_tate_turbulent_nusselt}
\alias{sieder_tate_turbulent_nusselt}
\alias{sieder_tate_turbulent_nusselt_f32}
\title{sieder_tate_turbulent_nusselt}
\description{
Tells you how well heat moves in a tube with rough flow when the fluid is much thicker at the wall than in the middle. Use it for oils and other fluids whose thickness changes a lot with temperature.
}
\usage{
sieder_tate_turbulent_nusselt(re, pr, viscosity_ratio)
sieder_tate_turbulent_nusselt_f32(re, pr, viscosity_ratio)
}
\arguments{
\item{re}{Input of sieder_tate_turbulent_nusselt. See the README for its unit and limits.}
\item{pr}{Input of sieder_tate_turbulent_nusselt. See the README for its unit and limits.}
\item{viscosity_ratio}{Input of sieder_tate_turbulent_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
