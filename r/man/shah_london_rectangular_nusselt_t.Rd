\name{shah_london_rectangular_nusselt_t}
\alias{shah_london_rectangular_nusselt_t}
\alias{shah_london_rectangular_nusselt_t_f32}
\title{shah_london_rectangular_nusselt_t}
\description{
Tells you the heat transfer in a rectangular duct with smooth flow, when the wall stays at one temperature. Use it after the flow and temperature patterns have settled along the duct.
}
\usage{
shah_london_rectangular_nusselt_t(aspect)
shah_london_rectangular_nusselt_t_f32(aspect)
}
\arguments{
\item{aspect}{Input of shah_london_rectangular_nusselt_t. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
