\name{mixed_convection_nusselt}
\alias{mixed_convection_nusselt}
\alias{mixed_convection_nusselt_f32}
\title{mixed_convection_nusselt}
\description{
Tells you the combined heat transfer when both a fan or pump and natural flow move the fluid. Use it when the two causes of flow have similar strength.
}
\usage{
mixed_convection_nusselt(nu_forced, nu_natural, exponent, assisting)
mixed_convection_nusselt_f32(nu_forced, nu_natural, exponent, assisting)
}
\arguments{
\item{nu_forced}{Input of mixed_convection_nusselt. See the README for its unit and limits.}
\item{nu_natural}{Input of mixed_convection_nusselt. See the README for its unit and limits.}
\item{exponent}{Input of mixed_convection_nusselt. See the README for its unit and limits.}
\item{assisting}{Input of mixed_convection_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
