\name{unheated_start_turbulent_factor}
\alias{unheated_start_turbulent_factor}
\alias{unheated_start_turbulent_factor_f32}
\title{unheated_start_turbulent_factor}
\description{
Tells you how an unheated front part changes heat transfer farther along a plate with rough flow. Multiply the local Nusselt number by this factor when heating starts after the front edge.
}
\usage{
unheated_start_turbulent_factor(xi_over_x)
unheated_start_turbulent_factor_f32(xi_over_x)
}
\arguments{
\item{xi_over_x}{Input of unheated_start_turbulent_factor. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
