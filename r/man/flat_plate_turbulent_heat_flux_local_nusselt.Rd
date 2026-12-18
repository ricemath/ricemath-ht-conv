\name{flat_plate_turbulent_heat_flux_local_nusselt}
\alias{flat_plate_turbulent_heat_flux_local_nusselt}
\alias{flat_plate_turbulent_heat_flux_local_nusselt_f32}
\title{flat_plate_turbulent_heat_flux_local_nusselt}
\description{
Tells you how well heat moves at one spot on a plate with rough flow and a fixed heat input per unit area. Use it for an evenly heated plate in fast flow.
}
\usage{
flat_plate_turbulent_heat_flux_local_nusselt(re, pr)
flat_plate_turbulent_heat_flux_local_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of flat_plate_turbulent_heat_flux_local_nusselt. See the README for its unit and limits.}
\item{pr}{Input of flat_plate_turbulent_heat_flux_local_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
