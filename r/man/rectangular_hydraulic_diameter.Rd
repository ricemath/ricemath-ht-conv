\name{rectangular_hydraulic_diameter}
\alias{rectangular_hydraulic_diameter}
\alias{rectangular_hydraulic_diameter_f32}
\title{rectangular_hydraulic_diameter}
\description{
Tells you which length to use for flow and heat transfer numbers in a rectangular duct. Use it before you form the Reynolds or Nusselt number.
}
\usage{
rectangular_hydraulic_diameter(width, height)
rectangular_hydraulic_diameter_f32(width, height)
}
\arguments{
\item{width}{Input of rectangular_hydraulic_diameter. See the README for its unit and limits.}
\item{height}{Input of rectangular_hydraulic_diameter. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
