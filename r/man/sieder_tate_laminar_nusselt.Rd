\name{sieder_tate_laminar_nusselt}
\alias{sieder_tate_laminar_nusselt}
\alias{sieder_tate_laminar_nusselt_f32}
\title{sieder_tate_laminar_nusselt}
\description{
Tells you how well heat moves in a tube with smooth flow when the fluid is much thicker at the wall than in the middle. Use it for oils in short tubes.
}
\usage{
sieder_tate_laminar_nusselt(re, pr, d_over_l, viscosity_ratio)
sieder_tate_laminar_nusselt_f32(re, pr, d_over_l, viscosity_ratio)
}
\arguments{
\item{re}{Input of sieder_tate_laminar_nusselt. See the README for its unit and limits.}
\item{pr}{Input of sieder_tate_laminar_nusselt. See the README for its unit and limits.}
\item{d_over_l}{Input of sieder_tate_laminar_nusselt. See the README for its unit and limits.}
\item{viscosity_ratio}{Input of sieder_tate_laminar_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
